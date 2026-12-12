//! Per-year areas (domain §6, design 015 §1 decisions 4–6) and the Library data (§2a).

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

fn views(cat: &Catalogue, log: &[Item], basis: Basis) -> Vec<(String, AreaView)> {
    cat.areas
        .iter()
        .map(|a| (a.id.clone(), area_view(cat, &a.id, log, basis).unwrap()))
        .collect()
}

fn stage(cat: &Catalogue, area: &str, log: &[Item], basis: Basis) -> u8 {
    match area_view(cat, area, log, basis).unwrap() {
        AreaView::Stages { stage, .. } => stage,
        other => panic!("{other:?}"),
    }
}

/// Stage 4 everywhere shared, all in 2026.
fn full_2026() -> Vec<(&'static str, &'static str, Date)> {
    let d = date!(2026 - 06 - 01);
    let mut e = Vec::new();
    for g in ["Matthew", "Mark", "Luke", "John"] {
        e.push(("gospel", g, d));
    }
    for b in ["Acts", "Romans", "Proverbs"] {
        e.push(("book", b, d));
    }
    for v in ["a 1:1", "b 1:1", "c 1:1", "d 1:1", "e 1:1", "f 1:1", "g 1:1", "h 1:1"] {
        e.push(("verse", v, d));
    }
    e.extend([
        ("served", "CG", d),
        ("served", "Zone", d),
        ("served", "Sunday Service", d),
    ]);
    e.push(("begin_taught", "Begin 1", d));
    e.extend([
        ("begin", "Begin 1", d),
        ("begin", "Begin 2", d),
        ("begin", "Begin 3", d),
    ]);
    e.extend(std::iter::repeat_n(("pnp", "", d), 10));
    e.extend(std::iter::repeat_n(("lesson", "x", d), 10));
    e.push(("equipping_module", "x", d));
    e.extend([("beyond", "", d), ("trip", "A", d), ("trip", "B", d)]);
    e.extend(std::iter::repeat_n(("gw_event", "", d), 3));
    e.extend(std::iter::repeat_n(("invite", "", d), 3));
    e.extend(std::iter::repeat_n(("invitee_joined", "", d), 2));
    e
}

#[test]
fn per_year_areas_are_giving_prayer_and_equipping() {
    let cat = seed();
    let yearly: Vec<&str> = cat
        .areas
        .iter()
        .filter(|a| a.window == Some(Window::Year))
        .map(|a| a.id.as_str())
        .collect();
    assert_eq!(yearly, ["giving", "prayer", "equipping"]);
}

#[test]
fn a_new_year_starts_area_cards_afresh() {
    let cat = seed();
    let log = items(&full_2026());
    assert_eq!(stage(&cat, "prayer", &log, Basis::Year(2026)), 4);
    assert_eq!(stage(&cat, "prayer", &log, Basis::Year(2027)), 0);
    assert_eq!(stage(&cat, "equipping", &log, Basis::Year(2027)), 0);
    assert_eq!(
        stage(&cat, "word", &log, Basis::Year(2027)),
        4,
        "all-time areas carry on"
    );
    match area_view(&cat, "prayer", &log, Basis::Year(2027)).unwrap() {
        AreaView::Stages { year, progress, .. } => {
            assert_eq!(year, Some(2027));
            assert_eq!(progress, "0 PnP attended");
        }
        other => panic!("{other:?}"),
    }
    match area_view(&cat, "word", &log, Basis::Year(2027)).unwrap() {
        AreaView::Stages { year, .. } => assert_eq!(year, None),
        other => panic!("{other:?}"),
    }
}

#[test]
fn overall_stage_does_not_drop_on_the_first_of_january() {
    let cat = seed();
    let mut log = full_2026();
    assert_eq!(
        overall_stage(&cat, &views(&cat, &items(&log), Basis::Carried(2026))),
        Some(4)
    );
    assert_eq!(
        overall_stage(&cat, &views(&cat, &items(&log), Basis::Carried(2027))),
        Some(4),
        "January 2027 still carries 2026"
    );
    // Logging one PnP early in 2027 never lowers it.
    log.push(("pnp", "", date!(2027 - 01 - 09)));
    assert_eq!(
        overall_stage(&cat, &views(&cat, &items(&log), Basis::Carried(2027))),
        Some(4)
    );
    // A whole year later, without reaching it again, it follows 2027 and 2028:
    // nothing in Equipping since 2026, so a fresh start.
    assert_eq!(
        overall_stage(&cat, &views(&cat, &items(&log), Basis::Carried(2028))),
        Some(0)
    );
    assert_eq!(
        overall_stage(&cat, &views(&cat, &items(&log), Basis::Year(2027))),
        Some(0),
        "this year's cards alone would show a fresh start"
    );
}

#[test]
fn carried_takes_the_higher_of_the_two_years() {
    let cat = seed();
    let log = items(&[
        ("pnp", "", date!(2026 - 03 - 01)),
        ("pnp", "", date!(2027 - 02 - 01)),
        ("pnp", "", date!(2027 - 03 - 01)),
        ("pnp", "", date!(2027 - 04 - 01)),
    ]);
    assert_eq!(
        stage(&cat, "prayer", &log, Basis::Carried(2027)),
        2,
        "this year is higher"
    );
    match area_view(&cat, "prayer", &log, Basis::Carried(2027)).unwrap() {
        AreaView::Stages { year, .. } => assert_eq!(year, Some(2027)),
        other => panic!("{other:?}"),
    }
    let log = items(&[("pnp", "", date!(2026 - 03 - 01)); 3]);
    match area_view(&cat, "prayer", &log, Basis::Carried(2027)).unwrap() {
        AreaView::Stages { stage, year, .. } => {
            assert_eq!(stage, 2);
            assert_eq!(year, Some(2026), "the view says which year it came from");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn active_years_are_newest_first_and_counted_only() {
    let cat = seed();
    let log = items(&[
        ("pnp", "", date!(2024 - 03 - 01)),
        ("pnp", "", date!(2026 - 03 - 01)),
        ("pnp", "", date!(2026 - 05 - 01)),
        ("lesson", "x", date!(2025 - 05 - 01)),
    ]);
    assert_eq!(active_years(&cat, "prayer", &log), [2026, 2024]);
    assert_eq!(active_years(&cat, "equipping", &log), [2025]);
    assert!(active_years(&cat, "giving", &log).is_empty());
}

#[test]
fn giving_ignores_values_without_a_score() {
    let cat = seed();
    let d = date!(2026 - 04 - 01);
    // An old free-form value has no score: it still meets "has gave", but is left out of the mean.
    let log = items(&[("gave", "monthly", d), ("gave", "≥10% of income", d)]);
    assert_eq!(stage(&cat, "giving", &log, Basis::Year(2026)), 4);
    let log = items(&[("gave", "monthly", d)]);
    assert_eq!(stage(&cat, "giving", &log, Basis::Year(2026)), 1);
}

#[test]
fn membership_starts_at_stage_one_and_reaches_four_when_baptised() {
    let cat = seed();
    assert_eq!(stage(&cat, "membership", &[], Basis::Year(2026)), 1);
    let log = items(&[("baptised", "", date!(2019 - 04 - 05))]);
    assert_eq!(stage(&cat, "membership", &log, Basis::Year(2026)), 4);
}

#[test]
fn strengths_and_areas_to_grow_leave_membership_out() {
    let cat = seed();
    let log = items(&[
        ("baptised", "", date!(2026 - 04 - 05)),
        ("invite", "", date!(2026 - 04 - 05)),
    ]);
    let ins = member_insights(&cat, &views(&cat, &log, Basis::Year(2026)), true);
    assert!(!ins.strengths.iter().any(|s| s == "Membership"), "{:?}", ins.strengths);
    assert!(
        ins.scores.iter().any(|s| s.area_id == "membership" && s.pct == 1.0),
        "still on the radar"
    );
}

#[test]
fn trend_carries_per_year_areas_into_january() {
    let cat = seed();
    let cg = [GroupMember {
        id: "daniel".into(),
        joined: date!(2025 - 01 - 01),
    }];
    let events: Vec<Event> = (0..3)
        .map(|n| Event {
            id: format!("p{n}"),
            item_id: format!("p{n}"),
            kind: EventKind::Submitted,
            subject_id: "daniel".into(),
            actor_id: "daniel".into(),
            source: Source::Member,
            activity_type: Some("pnp".into()),
            value: None,
            occurred_on: Some(date!(2026 - 12 - 01)),
            recorded_at: datetime!(2026-12-01 10:00 UTC) + Duration::minutes(n),
            requires_confirmation: false,
            note: None,
            request_key: None,
        })
        .collect();
    let months = [
        (YearMonth { year: 2026, month: 12 }, datetime!(2026-12-31 23:59 UTC)),
        (YearMonth { year: 2027, month: 1 }, datetime!(2027-01-31 23:59 UTC)),
    ];
    let trend = cg_trend(&cat, &cg, &events, &months);
    let prayer = |t: &TrendMonth| t.areas.iter().find(|(id, _)| id == "prayer").map(|(_, s)| *s);
    assert_eq!(prayer(&trend[0]), prayer(&trend[1]), "no January cliff");
    assert!(trend[0].areas.iter().all(|(id, _)| id != "membership"));
}

#[test]
fn library_data_is_complete() {
    let cat = seed();
    let names: Vec<&str> = cat.stages.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Starting Out",
            "Growing in Devotion",
            "Expanding Your Reach",
            "Becoming a Multiplying Disciple"
        ]
    );
    assert_eq!(cat.stage_name(2), "Growing in Devotion");
    assert_eq!(cat.stage_name(9), "Stage 9");
    for area in cat.areas.iter().filter(|a| a.display == Display::Stages) {
        for (i, s) in area.stages.iter().enumerate() {
            assert!(s.expect.is_some(), "{} stage {} has no Library text", area.id, i + 1);
        }
    }
    let labels: Vec<&str> = cat.library_verses.iter().map(|v| v.label.as_str()).collect();
    assert_eq!(labels.len(), 8);
    assert_eq!(labels.last(), Some(&"Graduation"));
    match &cat.activity_type("book").unwrap().field {
        Some(Field::Pick { options, .. }) => assert_eq!(options, &["Proverbs", "Exodus", "Joshua", "Acts", "Romans"]),
        other => panic!("{other:?}"),
    }
    assert!(cat.library.books_note.is_some());
}
