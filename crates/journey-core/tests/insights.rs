//! Per-member radar, insights, and completed Equipping & Evangelism stages (009).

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

fn views(cat: &Catalogue, log: &[Item]) -> Vec<(String, AreaView)> {
    cat.areas
        .iter()
        .map(|a| (a.id.clone(), area_view(cat, &a.id, log, Basis::Year(2026)).unwrap()))
        .collect()
}

#[test]
fn level_member_has_empty_insights_and_zero_radar() {
    let cat = seed();
    let ins = member_insights(&cat, &views(&cat, &[]), true);
    assert_eq!(ins.scores.len(), 10);
    // Membership stage 1 has no requirement (design 015), so it starts at 25%.
    for s in &ins.scores {
        let expected = if s.area_id == "membership" { 0.25 } else { 0.0 };
        assert_eq!(s.pct, expected, "{}", s.area_id);
    }
    assert!(ins.strengths.is_empty());
    assert!(ins.areas_to_grow.is_empty());
}

#[test]
fn picks_top_two_strengths_and_bottom_two_areas_to_grow() {
    let cat = seed();
    let d = date!(2026 - 05 - 01);
    let mut entries = vec![
        // Giving at stage 4 (should be hidden when include_member_only = false).
        ("gave", "≥10% of income", d),
        // Prayer at stage 2 (3 PnP => 50%).
        ("pnp", "", d),
        ("pnp", "", d),
        ("pnp", "", d),
        // Good Works at stage 4 (3 events => 100%).
        ("gw_event", "", d),
        ("gw_event", "", d),
        ("gw_event", "", d),
        // Mentoring at stage 1 (25%).
        ("begin", "Begin 1", d),
    ];
    // Equipping at stage 4 (10 lessons + 1 module => 100%).
    entries.push(("equipping_module", "Foundations", d));
    entries.extend(vec![("lesson", "Foundations", d); 10]);

    let v = views(&cat, &items(&entries));

    let cgl_ins = member_insights(&cat, &v, false);
    assert_eq!(cgl_ins.scores.len(), 9);
    assert!(!cgl_ins.scores.iter().any(|s| s.area_id == "giving"));
    assert_eq!(cgl_ins.strengths, ["Equipping", "Good Works"]);
    assert_eq!(cgl_ins.areas_to_grow, ["Growing in Word", "Serving"]);

    let member_ins = member_insights(&cat, &v, true);
    assert_eq!(member_ins.scores.len(), 10);
    assert_eq!(member_ins.strengths, ["Giving", "Equipping"]);
    assert_eq!(member_ins.areas_to_grow, ["Growing in Word", "Serving"]);
}

#[test]
fn equipping_and_evangelism_reach_stages_three_and_four() {
    let cat = seed();
    let d = date!(2026 - 06 - 01);
    let mut eq = vec![("lesson", "Foundations", d); 3];
    eq.push(("equipping_module", "Foundations", d));
    let log = items(&eq);
    assert!(matches!(
        area_view(&cat, "equipping", &log, Basis::Year(2026)),
        Some(AreaView::Stages { stage: 3, .. })
    ));

    eq.extend(vec![("lesson", "Foundations", d); 7]);
    let log = items(&eq);
    assert!(matches!(
        area_view(&cat, "equipping", &log, Basis::Year(2026)),
        Some(AreaView::Stages { stage: 4, .. })
    ));

    // Stage 3 needs 3 invites and 1 invited friend who joined a CG.
    let ev_log = items(&[("invite", "", d), ("invite", "", d), ("invitee_joined", "", d)]);
    assert!(matches!(
        area_view(&cat, "evangelism", &ev_log, Basis::Year(2026)),
        Some(AreaView::Stages { stage: 2, .. })
    ));
    let ev_log = items(&[
        ("invite", "", d),
        ("invite", "", d),
        ("invite", "", d),
        ("invitee_joined", "", d),
    ]);
    assert!(matches!(
        area_view(&cat, "evangelism", &ev_log, Basis::Year(2026)),
        Some(AreaView::Stages { stage: 3, .. })
    ));

    let ev_log4 = items(&[
        ("invite", "", d),
        ("invite", "", d),
        ("invite", "", d),
        ("invitee_joined", "", d),
        ("invitee_joined", "", d),
    ]);
    assert!(matches!(
        area_view(&cat, "evangelism", &ev_log4, Basis::Year(2026)),
        Some(AreaView::Stages { stage: 4, .. })
    ));
}
