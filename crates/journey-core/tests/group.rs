//! The CGL's per-area view of their CG (design 008).

use journey_core::*;
use time::macros::{date, datetime};
use time::{Date, Duration};

fn seed() -> Catalogue {
    Catalogue::parse(SEED_CATALOGUE).expect("seed catalogue is valid")
}

fn member(id: &str) -> GroupMember {
    GroupMember {
        id: id.into(),
        joined: date!(2026 - 01 - 01),
    }
}

/// Counted items: (member, type, value, day).
fn items(entries: &[(&str, &str, &str, Date)]) -> Vec<Item> {
    let events: Vec<Event> = entries
        .iter()
        .enumerate()
        .map(|(n, (who, ty, value, on))| Event {
            id: format!("e{n}"),
            item_id: format!("e{n}"),
            kind: EventKind::Submitted,
            subject_id: (*who).into(),
            actor_id: (*who).into(),
            source: Source::Member,
            activity_type: Some((*ty).into()),
            value: (!value.is_empty()).then(|| (*value).into()),
            occurred_on: Some(*on),
            recorded_at: datetime!(2026-10-01 0:00 UTC) + Duration::minutes(n as i64),
            requires_confirmation: false,
            note: None,
            request_key: None,
        })
        .collect();
    replay(&events)
}

#[test]
fn staged_area_lists_members_by_stage_with_the_mean() {
    let cat = seed();
    let d = date!(2026 - 05 - 01);
    let log = items(&[
        ("daniel", "gw_event", "", d),
        ("daniel", "gw_event", "", d),
        ("priya", "gw_event", "", d),
    ]);
    let cg = [member("daniel"), member("priya"), member("marcus")];
    match group_area(&cat, "goodworks", &cg, &log, Basis::Year(2026)) {
        Some(GroupArea::Stages {
            by_stage,
            mean,
            defined,
        }) => {
            assert_eq!(by_stage[0], ["marcus"]);
            assert_eq!(by_stage[1], ["priya"]);
            assert_eq!(by_stage[2], ["daniel"], "2 events meet stages 1–2");
            assert!((mean - 3.0 / 3.0).abs() < 1e-9);
            assert_eq!(defined, 4);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn undefined_stages_are_reported() {
    let cat = Catalogue::parse(
        r#"
[[areas]]
id = "equipping"
name = "Equipping"
display = { kind = "stages" }

[[areas.stages]]
next_step = "1 lesson"
rule = { count = { type = "lesson", n = 1 } }

[[areas.stages]]
next_step = "3 lessons"
rule = { count = { type = "lesson", n = 3 } }

[[areas.stages]]
next_step = "TBD"

[[areas.stages]]
next_step = "TBD"

[[activity_types]]
id = "lesson"
area = "equipping"
label = "Lesson"
"#,
    )
    .unwrap();
    match group_area(&cat, "equipping", &[member("daniel")], &[], Basis::Year(2026)) {
        Some(GroupArea::Stages { defined, by_stage, .. }) => {
            assert_eq!(defined, 2);
            assert_eq!(by_stage[0], ["daniel"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn per_year_areas_count_this_year_and_carry_last_years_stage() {
    let cat = seed();
    let log = items(&[
        ("daniel", "lesson", "x", date!(2025 - 08 - 01)),
        ("daniel", "lesson", "x", date!(2025 - 08 - 08)),
        ("daniel", "lesson", "x", date!(2025 - 08 - 15)),
        ("daniel", "lesson", "x", date!(2026 - 09 - 01)),
    ]);
    match group_area(&cat, "equipping", &[member("daniel")], &log, Basis::Year(2026)) {
        Some(GroupArea::Stages { by_stage, .. }) => assert_eq!(by_stage[1], ["daniel"], "one lesson this year"),
        other => panic!("{other:?}"),
    }
    match group_area(&cat, "equipping", &[member("daniel")], &log, Basis::Carried(2026)) {
        Some(GroupArea::Stages { by_stage, .. }) => assert_eq!(by_stage[2], ["daniel"], "last year's 3 lessons"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn membership_is_staged_with_everyone_at_stage_one_or_more() {
    let cat = seed();
    let log = items(&[("priya", "baptised", "", date!(2026 - 04 - 05))]);
    let cg = [member("daniel"), member("priya")];
    match group_area(&cat, "membership", &cg, &log, Basis::Year(2026)) {
        Some(GroupArea::Stages { by_stage, .. }) => {
            assert!(by_stage[0].is_empty(), "stage 1 has no requirement");
            assert_eq!(by_stage[1], ["daniel"]);
            assert_eq!(by_stage[4], ["priya"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn count_areas_give_a_number_per_member() {
    let cat = Catalogue::parse(
        r#"
[[areas]]
id = "prayer"
name = "Prayer"
display = { kind = "count", activity_type = "pnp", label = "PnP attended" }

[[activity_types]]
id = "pnp"
area = "prayer"
label = "Attended PnP"
"#,
    )
    .unwrap();
    let log = items(&[
        ("priya", "pnp", "", date!(2026 - 04 - 05)),
        ("priya", "pnp", "", date!(2026 - 05 - 05)),
    ]);
    let cg = [member("daniel"), member("priya")];
    match group_area(&cat, "prayer", &cg, &log, Basis::Year(2026)) {
        Some(GroupArea::Numbers { values, .. }) => {
            assert_eq!(values, [("daniel".to_string(), 0), ("priya".to_string(), 2)]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn only_each_members_own_items_count() {
    let cat = seed();
    let log = items(&[("priya", "invite", "", date!(2026 - 04 - 05))]);
    match group_area(&cat, "evangelism", &[member("daniel")], &log, Basis::Year(2026)) {
        Some(GroupArea::Stages { by_stage, .. }) => assert_eq!(by_stage[0], ["daniel"]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn empty_cg_or_unknown_area_is_none() {
    let cat = seed();
    assert_eq!(group_area(&cat, "word", &[], &[], Basis::Year(2026)), None);
    assert_eq!(
        group_area(&cat, "nope", &[member("daniel")], &[], Basis::Year(2026)),
        None
    );
}

// ------------------------------------------------------------------ design 007

fn views_for(cat: &Catalogue, items: &[Item]) -> Vec<(String, AreaView)> {
    cat.areas
        .iter()
        .map(|a| (a.id.clone(), area_view(cat, &a.id, items, Basis::Year(2026)).unwrap()))
        .collect()
}

#[test]
fn overall_stage_is_the_lowest_staged_area() {
    let cat = seed();
    let d = date!(2026 - 05 - 01);
    assert_eq!(overall_stage(&cat, &views_for(&cat, &[])), Some(0));

    // Stage 1 in every shared staged category; Membership (in_overall = false) and member-only Giving don't cap it.
    let log = items(&[
        ("daniel", "gospel", "Mark", d),
        ("daniel", "verse", "a 1:1", d),
        ("daniel", "verse", "b 1:1", d),
        ("daniel", "served", "CG", d),
        ("daniel", "served", "Zone", d),
        ("daniel", "begin", "Begin 1", d),
        ("daniel", "pnp", "", d),
        ("daniel", "lesson", "x", d),
        ("daniel", "beyond", "", d),
        ("daniel", "gw_event", "", d),
        ("daniel", "invite", "", d),
    ]);
    assert_eq!(overall_stage(&cat, &views_for(&cat, &log)), Some(1));
}

#[test]
fn baptism_never_holds_overall_stage_back_or_lifts_it() {
    let cat = seed();
    let d = date!(2026 - 05 - 01);
    let mut entries = vec![("daniel", "invite", "", d)];
    let before = overall_stage(&cat, &views_for(&cat, &items(&entries)));
    entries.push(("daniel", "baptised", "", d));
    let after = overall_stage(&cat, &views_for(&cat, &items(&entries)));
    assert_eq!(before, Some(0));
    assert_eq!(after, Some(0), "Membership is out of overall stage");
}

#[test]
fn reaching_every_defined_stage_does_not_hold_anyone_back() {
    let cat = Catalogue::parse(
        r#"
[[areas]]
id = "equipping"
name = "Equipping"
display = { kind = "stages" }

[[areas.stages]]
next_step = "1 lesson"
rule = { count = { type = "lesson", n = 1 } }

[[areas.stages]]
next_step = "3 lessons"
rule = { count = { type = "lesson", n = 3 } }

[[areas.stages]]
next_step = "TBD"

[[areas.stages]]
next_step = "TBD"

[[areas]]
id = "evangelism"
name = "Evangelism"
display = { kind = "stages" }

[[areas.stages]]
next_step = "1 invite"
rule = { count = { type = "invite", n = 1 } }

[[areas.stages]]
next_step = "2 invites"
rule = { count = { type = "invite", n = 2 } }

[[areas.stages]]
next_step = "3 invites"
rule = { count = { type = "invite", n = 3 } }

[[areas.stages]]
next_step = "4 invites"
rule = { count = { type = "invite", n = 4 } }

[[activity_types]]
id = "lesson"
area = "equipping"
label = "Lesson"

[[activity_types]]
id = "invite"
area = "evangelism"
label = "Invite"
"#,
    )
    .unwrap();
    let d = date!(2026 - 05 - 01);
    // Equipping defines stages 1–2 only. Stage 2 there is "all of it so far".
    let mut entries = vec![("daniel", "lesson", "x", d); 3];
    entries.push(("daniel", "invite", "", d));
    let views = views_for(&cat, &items(&entries));
    assert_eq!(overall_stage(&cat, &views), Some(1), "Evangelism stage 1 is the lowest");
}

fn stages(mean: f64, defined: usize) -> GroupArea {
    GroupArea::Stages {
        by_stage: Default::default(),
        mean,
        defined,
    }
}

#[test]
fn focus_picks_strongest_and_thinnest_areas() {
    let cat = seed();
    let groups = vec![
        ("word".to_string(), stages(2.0, 4)),
        // Membership is out of the focus even at the top (in_overall = false).
        ("membership".to_string(), stages(4.0, 4)),
        ("serving".to_string(), stages(0.5, 4)),
        ("equipping".to_string(), stages(1.5, 2)), // 75% of its defined stages
        ("missions".to_string(), stages(0.0, 4)),
        ("goodworks".to_string(), stages(1.0, 4)),
    ];
    assert_eq!(
        cg_focus(&cat, &groups, 5),
        Some(CgFocus {
            growing: vec!["equipping".into(), "word".into()],
            room: vec!["missions".into(), "serving".into()],
        })
    );
}

#[test]
fn no_focus_for_a_small_cg_or_when_everything_is_level() {
    let cat = seed();
    let groups = vec![
        ("word".to_string(), stages(2.0, 4)),
        ("serving".to_string(), stages(0.0, 4)),
    ];
    assert_eq!(cg_focus(&cat, &groups, FOCUS_MIN_MEMBERS - 1), None);
    let level = vec![
        ("word".to_string(), stages(0.0, 4)),
        ("serving".to_string(), stages(0.0, 4)),
    ];
    assert_eq!(cg_focus(&cat, &level, 6), None);
}
