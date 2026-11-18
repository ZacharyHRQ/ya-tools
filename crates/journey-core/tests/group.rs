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
    match group_area(&cat, "goodworks", &cg, &log, &cat.cycle) {
        Some(GroupArea::Stages {
            by_stage,
            mean,
            defined,
        }) => {
            assert_eq!(by_stage[0], ["marcus"]);
            assert_eq!(by_stage[1], ["priya"]);
            assert_eq!(by_stage[3], ["daniel"], "2 events meet stages 1–3");
            assert!((mean - 4.0 / 3.0).abs() < 1e-9);
            assert_eq!(defined, 4);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn undefined_stages_are_reported() {
    let cat = seed();
    match group_area(&cat, "equipping", &[member("daniel")], &[], &cat.cycle) {
        Some(GroupArea::Stages { defined, by_stage, .. }) => {
            assert_eq!(defined, 2);
            assert_eq!(by_stage[0], ["daniel"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn late_joiner_is_placed_by_their_scaled_target() {
    let cat = seed();
    let log = items(&[
        ("daniel", "lesson", "x", date!(2026 - 08 - 01)),
        ("daniel", "lesson", "x", date!(2026 - 09 - 01)),
    ]);
    let july = GroupMember {
        id: "daniel".into(),
        joined: date!(2026 - 07 - 01),
    };
    match group_area(&cat, "equipping", &[july], &log, &cat.cycle) {
        Some(GroupArea::Stages { by_stage, .. }) => assert_eq!(by_stage[2], ["daniel"]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn membership_splits_into_yes_and_not_yet() {
    let cat = seed();
    let log = items(&[("priya", "baptised", "", date!(2026 - 04 - 05))]);
    let cg = [member("daniel"), member("priya")];
    assert_eq!(
        group_area(&cat, "membership", &cg, &log, &cat.cycle),
        Some(GroupArea::YesNo {
            yes_label: "Baptised".into(),
            yes: vec!["priya".into()],
            no: vec!["daniel".into()],
        })
    );
}

#[test]
fn count_areas_give_a_number_per_member() {
    let cat = seed();
    let log = items(&[
        ("priya", "pnp", "", date!(2026 - 04 - 05)),
        ("priya", "pnp", "", date!(2026 - 05 - 05)),
    ]);
    let cg = [member("daniel"), member("priya")];
    match group_area(&cat, "prayer", &cg, &log, &cat.cycle) {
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
    match group_area(&cat, "evangelism", &[member("daniel")], &log, &cat.cycle) {
        Some(GroupArea::Stages { by_stage, .. }) => assert_eq!(by_stage[0], ["daniel"]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn empty_cg_or_unknown_area_is_none() {
    let cat = seed();
    assert_eq!(group_area(&cat, "word", &[], &[], &cat.cycle), None);
    assert_eq!(group_area(&cat, "nope", &[member("daniel")], &[], &cat.cycle), None);
}

// ------------------------------------------------------------------ design 007

fn views_for(cat: &Catalogue, items: &[Item], joined: Date) -> Vec<(String, AreaView)> {
    cat.areas
        .iter()
        .map(|a| {
            (
                a.id.clone(),
                area_view_for(cat, &a.id, items, &cat.cycle, joined).unwrap(),
            )
        })
        .collect()
}

#[test]
fn overall_stage_is_the_lowest_staged_area() {
    let cat = seed();
    let d = date!(2026 - 05 - 01);
    assert_eq!(overall_stage(&cat, &views_for(&cat, &[], d)), Some(0));

    // Stage 1 in every staged area; Membership (yes/no) and Prayer (count) don't count.
    let log = items(&[
        ("daniel", "gospel", "Mark", d),
        ("daniel", "verse", "a 1:1", d),
        ("daniel", "verse", "b 1:1", d),
        ("daniel", "served", "CG", d),
        ("daniel", "served", "Zone", d),
        ("daniel", "begin", "Begin 1", d),
        ("daniel", "lesson", "x", d),
        ("daniel", "beyond", "", d),
        ("daniel", "gw_event", "", d),
        ("daniel", "invite", "", d),
    ]);
    assert_eq!(
        overall_stage(&cat, &views_for(&cat, &log, date!(2026 - 01 - 01))),
        Some(1)
    );
}

#[test]
fn reaching_every_defined_stage_does_not_hold_anyone_back() {
    let cat = seed();
    let d = date!(2026 - 05 - 01);
    // Equipping defines stages 1–2 only. Stage 2 there is "all of it so far".
    let mut entries = vec![("daniel", "lesson", "x", d); 3];
    entries.push(("daniel", "invite", "", d));
    let views: Vec<(String, AreaView)> = views_for(&cat, &items(&entries), date!(2026 - 01 - 01))
        .into_iter()
        .filter(|(id, _)| id == "equipping" || id == "evangelism")
        .collect();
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
    let groups = vec![
        ("word".to_string(), stages(2.0, 4)),
        (
            "membership".to_string(),
            GroupArea::YesNo {
                yes_label: "Baptised".into(),
                yes: vec![],
                no: vec![],
            },
        ),
        ("serving".to_string(), stages(0.5, 4)),
        ("equipping".to_string(), stages(1.5, 2)), // 75% of its defined stages
        ("missions".to_string(), stages(0.0, 4)),
        ("goodworks".to_string(), stages(1.0, 4)),
    ];
    assert_eq!(
        cg_focus(&groups, 5),
        Some(CgFocus {
            growing: vec!["equipping".into(), "word".into()],
            room: vec!["missions".into(), "serving".into()],
        })
    );
}

#[test]
fn no_focus_for_a_small_cg_or_when_everything_is_level() {
    let groups = vec![
        ("word".to_string(), stages(2.0, 4)),
        ("serving".to_string(), stages(0.0, 4)),
    ];
    assert_eq!(cg_focus(&groups, FOCUS_MIN_MEMBERS - 1), None);
    let level = vec![
        ("word".to_string(), stages(0.0, 4)),
        ("serving".to_string(), stages(0.0, 4)),
    ];
    assert_eq!(cg_focus(&level, 6), None);
}
