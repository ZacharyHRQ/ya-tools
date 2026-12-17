//! "You're here" on the journey map (design 020, domain §5): the stage a member
//! is working through, and how many categories have reached it.

use journey_core::*;
use time::macros::{date, datetime};
use time::{Date, Duration};

fn seed() -> Catalogue {
    Catalogue::parse(SEED_CATALOGUE).expect("seed catalogue is valid")
}

fn items(entries: &[(&str, &str, Date)]) -> Vec<Item> {
    let events: Vec<Event> = entries
        .iter()
        .enumerate()
        .map(|(n, (ty, val, on))| Event {
            id: format!("e{n}"),
            item_id: format!("e{n}"),
            kind: EventKind::Submitted,
            subject_id: "daniel".into(),
            actor_id: "grace".into(),
            source: Source::Cgl,
            activity_type: Some((*ty).into()),
            value: (!val.is_empty()).then(|| (*val).into()),
            occurred_on: Some(*on),
            recorded_at: datetime!(2026-01-01 0:00 UTC) + Duration::minutes(n as i64),
            requires_confirmation: false,
            note: None,
            request_key: None,
        })
        .collect();
    replay(&events)
}

fn progress(log: &[Item], year: i32) -> StageProgress {
    let cat = seed();
    let carried: Vec<(String, AreaView)> = cat
        .areas
        .iter()
        .map(|a| (a.id.clone(), area_view(&cat, &a.id, log, Basis::Carried(year)).unwrap()))
        .collect();
    stage_progress(&cat, &carried).expect("the seed catalogue has staged categories")
}

/// Stage 1 in all eight shared categories, all in 2026.
fn stage_1() -> Vec<(&'static str, &'static str, Date)> {
    let d = date!(2026 - 06 - 01);
    vec![
        ("gospel", "Mark", d),
        ("verse", "John 3:16", d),
        ("verse", "Romans 12:1", d),
        ("served", "CG", d),
        ("served", "Zone", d),
        ("begin", "Begin 1", d),
        ("pnp", "", d),
        ("lesson", "Foundations", d),
        ("beyond", "", d),
        ("gw_event", "", d),
        ("invite", "", d),
    ]
}

#[test]
fn a_new_member_is_at_stage_1() {
    let p = progress(&[], 2026);
    assert_eq!((p.walking, p.reached, p.total), (1, 0, 8));
}

#[test]
fn giving_and_membership_do_not_count() {
    let d = date!(2026 - 06 - 01);
    let p = progress(&items(&[("gave", "≥10% of income", d), ("baptised", "", d)]), 2026);
    assert_eq!((p.walking, p.reached, p.total), (1, 0, 8));
}

#[test]
fn one_category_short_stays_on_the_stage() {
    let mut log = stage_1();
    log.pop();
    let p = progress(&items(&log), 2026);
    assert_eq!((p.walking, p.reached, p.total), (1, 7, 8));
}

#[test]
fn reaching_a_stage_moves_on_to_the_next() {
    let p = progress(&items(&stage_1()), 2026);
    assert_eq!(p.walking, 2);
    // Beyond Conference meets Missions stages 1 and 2.
    assert_eq!((p.reached, p.total), (1, 8));
}

#[test]
fn a_stage_is_kept_across_1_january() {
    assert_eq!(progress(&items(&stage_1()), 2027).walking, 2);
}

#[test]
fn stage_4_is_the_last() {
    let d = date!(2026 - 06 - 01);
    let mut log = stage_1();
    for g in ["Matthew", "Luke", "John"] {
        log.push(("gospel", g, d));
    }
    for b in ["Acts", "Romans", "Proverbs"] {
        log.push(("book", b, d));
    }
    for v in ["a 1:1", "b 1:1", "c 1:1", "d 1:1", "e 1:1", "f 1:1"] {
        log.push(("verse", v, d));
    }
    log.extend([
        ("served", "Sunday Service", d),
        ("begin", "Begin 2", d),
        ("begin", "Begin 3", d),
        ("begin_taught", "Begin 1", d),
        ("equipping_module", "Foundations", d),
        ("trip", "", d),
        ("trip", "", d),
        ("bc_project", "", d),
        ("gw_event", "", d),
        ("invite", "", d),
        ("invite", "", d),
        ("invitee_joined", "", d),
        ("invitee_joined", "", d),
    ]);
    log.extend([("pnp", "", d); 9]);
    log.extend([("lesson", "Foundations", d); 9]);
    let p = progress(&items(&log), 2026);
    assert_eq!((p.walking, p.reached, p.total), (4, 8, 8));
}

#[test]
fn the_log_link_points_at_what_is_still_missing() {
    let cat = seed();
    let d = date!(2026 - 06 - 01);
    let missing = |log: &[Item], area: &str, stage: u8| {
        missing_activity(&cat, area, stage, log, Basis::Year(2026)).map(str::to_string)
    };
    assert_eq!(missing(&[], "word", 1).as_deref(), Some("gospel"));
    let log = items(&[("gospel", "Mark", d)]);
    assert_eq!(missing(&log, "word", 1).as_deref(), Some("verse"));
    assert_eq!(
        missing(&[], "mentoring", 4).as_deref(),
        Some("begin"),
        "earlier stages come first"
    );
    assert_eq!(missing(&[], "membership", 1), None, "no requirement");
    assert_eq!(missing(&items(&[("pnp", "", d)]), "prayer", 1), None, "already reached");
}

#[test]
fn the_log_link_skips_what_is_waiting_for_a_leader() {
    let cat = seed();
    let mut log = items(&[("gospel", "Mark", date!(2026 - 06 - 01))]);
    log[0].state = ItemState::Pending;
    assert_eq!(
        missing_activity(&cat, "word", 1, &log, Basis::Year(2026)),
        Some("verse")
    );
}
