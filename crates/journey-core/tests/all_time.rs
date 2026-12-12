//! All-time and per-year tracking (domain §6), Prayer stages, Giving averages, and Quiz verses.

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
            actor_id: "daniel".into(),
            source: Source::Member,
            activity_type: Some((*ty).into()),
            value: (!val.is_empty()).then(|| (*val).into()),
            occurred_on: Some(*on),
            recorded_at: datetime!(2026-10-01 0:00 UTC) + Duration::minutes(n as i64),
            requires_confirmation: false,
            note: None,
            request_key: None,
        })
        .collect();
    replay(&events)
}

fn stage(area: &str, log: &[Item]) -> u8 {
    stage_in(area, log, Basis::Year(2026))
}

fn stage_in(area: &str, log: &[Item], basis: Basis) -> u8 {
    let cat = seed();
    match area_view(&cat, area, log, basis).expect("known area") {
        AreaView::Stages { stage, .. } => stage,
        other => panic!("{area} is not staged: {other:?}"),
    }
}

#[test]
fn earlier_years_count_only_for_all_time_areas() {
    let old = date!(2024 - 05 - 12);
    let log = items(&[
        ("pnp", "", old),
        ("lesson", "Foundations", old),
        ("gave", "<5% of income", old),
        ("gw_event", "", old),
    ]);
    // Giving, Prayer and Equipping count per calendar year (domain §6).
    assert_eq!(stage("prayer", &log), 0);
    assert_eq!(stage("equipping", &log), 0);
    assert_eq!(stage("giving", &log), 0);
    assert_eq!(stage("goodworks", &log), 1);
    // The year they happened in still shows them.
    assert_eq!(stage_in("prayer", &log, Basis::Year(2024)), 1);
    assert_eq!(stage_in("equipping", &log, Basis::Year(2024)), 1);
    assert_eq!(stage_in("giving", &log, Basis::Year(2024)), 1);
}

#[test]
fn prayer_reaches_stages_one_to_four_by_pnp_count() {
    let d = date!(2026 - 03 - 01);
    assert_eq!(stage("prayer", &[]), 0);
    assert_eq!(stage("prayer", &items(&[("pnp", "", d); 1])), 1);
    assert_eq!(stage("prayer", &items(&[("pnp", "", d); 2])), 1);
    assert_eq!(stage("prayer", &items(&[("pnp", "", d); 3])), 2);
    assert_eq!(stage("prayer", &items(&[("pnp", "", d); 8])), 3);
    assert_eq!(stage("prayer", &items(&[("pnp", "", d); 10])), 4);
}

#[test]
fn giving_stages_follow_the_years_average_and_stay_member_only() {
    let cat = seed();
    let d = date!(2026 - 04 - 01);
    assert_eq!(stage("giving", &[]), 0);
    assert_eq!(stage("giving", &items(&[("gave", "<5% of income", d)])), 1);
    assert_eq!(
        stage("giving", &items(&[("gave", "<5% of income", d); 3])),
        1,
        "three <5% entries average 2.5: still stage 1"
    );
    // Bands score 2.5 / 6 / 8 / 10: stage 2 needs an average of 5, stage 3 of 7, stage 4 of 10.
    assert_eq!(stage("giving", &items(&[("gave", "5–7% of income", d)])), 2);
    assert_eq!(stage("giving", &items(&[("gave", "7–9% of income", d)])), 3);
    assert_eq!(
        stage(
            "giving",
            &items(&[("gave", "<5% of income", d), ("gave", "≥10% of income", d)])
        ),
        2,
        "average 6.25 meets stage 2"
    );
    assert_eq!(
        stage(
            "giving",
            &items(&[("gave", "5–7% of income", d), ("gave", "7–9% of income", d)])
        ),
        3,
        "average 7 meets stage 3"
    );
    assert_eq!(
        stage(
            "giving",
            &items(&[("gave", "7–9% of income", d), ("gave", "≥10% of income", d)])
        ),
        3,
        "average 9 is below 10"
    );
    assert_eq!(
        stage("giving", &items(&[("gave", "5–9% of income", d)])),
        1,
        "the retired 5–9% band has no score: it counts for stage 1 only"
    );
    assert_eq!(stage("giving", &items(&[("gave", "≥10% of income", d)])), 4);
    assert_eq!(
        stage(
            "giving",
            &items(&[
                ("gave", "≥10% of income", date!(2025 - 12 - 31)),
                ("gave", "<5% of income", d)
            ])
        ),
        1,
        "last year's entries are not in this year's average"
    );

    let giving = cat.area("giving").unwrap();
    assert!(cat.is_member_only(giving));
    assert!(cat.is_member_only_type("gave"));
    let cgl = Actor {
        person_id: "grace".into(),
        role: Role::Cgl,
    };
    let scope = Scope {
        leads: vec!["daniel".into()],
    };
    assert!(!can(&cgl, &scope, Action::ViewGiving, "daniel", None, &cat));
}

#[test]
fn seed_quiz_verses_are_valid() {
    let cat = seed();
    assert_eq!(cat.quiz_verses.len(), 16);
    for q in &cat.quiz_verses {
        assert!(
            q.text.to_lowercase().contains(&q.blank.to_lowercase()),
            "{}",
            q.reference
        );
    }
    let bad = SEED_CATALOGUE.replacen("blank = \"lamp\"", "blank = \"nonexistent\"", 1);
    assert!(matches!(
        Catalogue::parse(&bad),
        Err(CatalogueError::InvalidQuizVerse { .. })
    ));
}
