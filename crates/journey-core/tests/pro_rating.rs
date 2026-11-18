//! Per-cycle areas and pro-rated targets (design 006, §5).
//! Seed cycle: 2026-01-01 to 2026-12-31 (365 days).

use journey_core::*;
use time::macros::{date, datetime};
use time::{Date, Duration};

fn seed() -> Catalogue {
    Catalogue::parse(SEED_CATALOGUE).expect("seed catalogue is valid")
}

/// Counted items for one member, one per (type, day).
fn items(entries: &[(&str, Date)]) -> Vec<Item> {
    let events: Vec<Event> = entries
        .iter()
        .enumerate()
        .map(|(n, (ty, on))| Event {
            id: format!("e{n}"),
            item_id: format!("e{n}"),
            kind: EventKind::Submitted,
            subject_id: "daniel".into(),
            actor_id: "daniel".into(),
            source: Source::Member,
            activity_type: Some((*ty).into()),
            value: Some("Foundations".into()),
            occurred_on: Some(*on),
            recorded_at: datetime!(2026-10-01 0:00 UTC) + Duration::minutes(n as i64),
            requires_confirmation: false,
            note: None,
            request_key: None,
        })
        .collect();
    replay(&events)
}

fn view(area: &str, items: &[Item], joined: Date) -> AreaView {
    let cat = seed();
    area_view_for(&cat, area, items, &cat.cycle, joined).expect("known area")
}

fn stage(area: &str, items: &[Item], joined: Date) -> u8 {
    match view(area, items, joined) {
        AreaView::Stages { stage, .. } => stage,
        other => panic!("{area} is not staged: {other:?}"),
    }
}

#[test]
fn pro_rated_scales_with_time_in_the_cycle() {
    let cycle = seed().cycle;
    assert_eq!(pro_rated(3, &cycle, date!(2026 - 01 - 01)), 3, "day one: full target");
    assert_eq!(
        pro_rated(3, &cycle, date!(2025 - 06 - 01)),
        3,
        "joined before the cycle: full target"
    );
    assert_eq!(
        pro_rated(3, &cycle, date!(2026 - 07 - 01)),
        2,
        "184 of 365 days, rounded up"
    );
    assert_eq!(pro_rated(10, &cycle, date!(2026 - 07 - 01)), 6);
    assert_eq!(pro_rated(3, &cycle, date!(2026 - 12 - 01)), 1, "never below 1");
    assert_eq!(
        pro_rated(3, &cycle, date!(2027 - 02 - 01)),
        1,
        "after the cycle: still at least 1"
    );
    assert_eq!(pro_rated(0, &cycle, date!(2026 - 07 - 01)), 0);
}

#[test]
fn late_joiner_reaches_the_same_stage_for_the_same_faithfulness() {
    let two_lessons = items(&[("lesson", date!(2026 - 08 - 01)), ("lesson", date!(2026 - 09 - 01))]);
    assert_eq!(
        stage("equipping", &two_lessons, date!(2026 - 01 - 01)),
        1,
        "day one needs 3 for stage 2"
    );
    assert_eq!(
        stage("equipping", &two_lessons, date!(2026 - 07 - 01)),
        2,
        "July joiner needs 2"
    );
}

#[test]
fn area_view_means_joined_at_the_cycle_start() {
    let cat = seed();
    let two_lessons = items(&[("lesson", date!(2026 - 08 - 01)), ("lesson", date!(2026 - 09 - 01))]);
    assert_eq!(
        area_view(&cat, "equipping", &two_lessons, &cat.cycle),
        area_view_for(&cat, "equipping", &two_lessons, &cat.cycle, cat.cycle.start)
    );
}

#[test]
fn next_step_shows_the_scaled_target() {
    let one_lesson = items(&[("lesson", date!(2026 - 08 - 01))]);
    let next = |joined| match view("equipping", &one_lesson, joined) {
        AreaView::Stages { next_step, .. } => next_step.expect("a next step"),
        other => panic!("{other:?}"),
    };
    assert_eq!(next(date!(2026 - 01 - 01)), "Attend 3 Equipping lessons");
    assert_eq!(next(date!(2026 - 07 - 01)), "Attend 2 Equipping lessons");
    // A December joiner's stage 2 target is 1, so one lesson already reaches it.
    assert_eq!(stage("equipping", &one_lesson, date!(2026 - 12 - 01)), 2);
}

#[test]
fn carry_over_areas_count_whenever_it_happened() {
    let joined = date!(2026 - 01 - 01);
    let before = items(&[("gw_event", date!(2025 - 11 - 08))]);
    assert_eq!(
        stage("goodworks", &before, joined),
        1,
        "Good Works before the cycle still counts"
    );
    let after = items(&[("gw_event", date!(2027 - 01 - 09))]);
    assert_eq!(
        stage("goodworks", &after, joined),
        0,
        "a later cycle's entry doesn't count in this one"
    );
}

#[test]
fn per_cycle_areas_start_fresh() {
    let last_year = items(&[("lesson", date!(2025 - 11 - 08))]);
    assert_eq!(stage("equipping", &last_year, date!(2026 - 01 - 01)), 0);
}

#[test]
fn seed_marks_the_three_per_cycle_types() {
    let cat = seed();
    let per_cycle: Vec<&str> = cat
        .activity_types
        .iter()
        .filter(|t| t.per_cycle)
        .map(|t| t.id.as_str())
        .collect();
    assert_eq!(per_cycle, ["gave", "pnp", "lesson"]);
    assert!(cat.area("equipping").unwrap().is_pro_rated(&cat));
    assert!(!cat.area("word").unwrap().is_pro_rated(&cat));
    assert!(!cat.area("giving").unwrap().is_pro_rated(&cat), "not staged");
}
