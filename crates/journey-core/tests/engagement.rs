use journey_core::*;
use time::macros::{date, datetime};
use time::{Date, Duration};

fn seed() -> Catalogue {
    Catalogue::parse(SEED_CATALOGUE).expect("seed catalogue is valid")
}

fn ev(id: &str, subject: &str, ty: &str, val: Option<&str>, on: Date, recorded_at: time::OffsetDateTime) -> Event {
    Event {
        id: id.into(),
        item_id: id.into(),
        kind: EventKind::Submitted,
        subject_id: subject.into(),
        actor_id: subject.into(),
        source: Source::Member,
        activity_type: Some(ty.into()),
        value: val.map(Into::into),
        occurred_on: Some(on),
        recorded_at,
        requires_confirmation: false,
        note: None,
        request_key: None,
    }
}

#[test]
fn personal_rhythm_counts_weeks_with_monday_grace_and_excludes_voided() {
    let today = date!(2026 - 12 - 14); // Monday
    let mut events = vec![
        ev(
            "e1",
            "daniel",
            "pnp",
            None,
            date!(2026 - 11 - 24),
            datetime!(2026-11-24 10:00 UTC),
        ),
        ev(
            "e2",
            "daniel",
            "pnp",
            None,
            date!(2026 - 12 - 02),
            datetime!(2026-12-02 10:00 UTC),
        ),
        ev(
            "e3",
            "daniel",
            "pnp",
            None,
            date!(2026 - 12 - 09),
            datetime!(2026-12-09 10:00 UTC),
        ),
        ev(
            "e4",
            "daniel",
            "pnp",
            None,
            date!(2026 - 12 - 14),
            datetime!(2026-12-14 10:00 UTC),
        ),
    ];
    events.push(Event {
        id: "v4".into(),
        item_id: "e4".into(),
        kind: EventKind::Voided,
        subject_id: "daniel".into(),
        actor_id: "daniel".into(),
        source: Source::Member,
        activity_type: None,
        value: None,
        occurred_on: None,
        recorded_at: datetime!(2026-12-14 10:05 UTC),
        requires_confirmation: false,
        note: Some("Deleted".into()),
        request_key: None,
    });

    let items = replay(&events);
    let r = personal_rhythm(&items, today);
    assert!(!r.active_this_week, "voided item does not count for this week");
    assert_eq!(r.current_weeks, 3, "Monday grace keeps the 3-week rhythm active");
    assert_eq!(r.best_weeks, 3);
    assert_eq!(r.last_4_weeks, [true, true, true, false]);
    assert_eq!(r.recent_30d_entries, 3);
}

#[test]
fn insights_threshold_and_giving_never_in_areas_to_grow() {
    let cat = seed();
    let d = date!(2026 - 06 - 01);

    // Only 2 shared staged areas started (< SNAPSHOT_MIN_STARTED = 3): insights stay empty.
    let two_events = vec![
        ev("a1", "priya", "pnp", None, d, datetime!(2026-06-01 10:00 UTC)),
        ev("a2", "priya", "gw_event", None, d, datetime!(2026-06-01 10:01 UTC)),
    ];
    let two_items = replay(&two_events);
    let two_views: Vec<_> = cat
        .areas
        .iter()
        .map(|a| {
            (
                a.id.clone(),
                area_view(&cat, &a.id, &two_items, Basis::Year(2026)).unwrap(),
            )
        })
        .collect();
    assert_eq!(started_shared_areas(&cat, &two_views), 2);
    let two_ins = member_insights(&cat, &two_views, true);
    assert!(two_ins.strengths.is_empty());
    assert!(two_ins.areas_to_grow.is_empty());

    // Add 3rd shared area (Evangelism Stage 1) while Giving is 0: Giving must not appear in areas_to_grow.
    let mut three_events = two_events;
    three_events.push(ev("a3", "priya", "invite", None, d, datetime!(2026-06-01 10:02 UTC)));
    let three_items = replay(&three_events);
    let three_views: Vec<_> = cat
        .areas
        .iter()
        .map(|a| {
            (
                a.id.clone(),
                area_view(&cat, &a.id, &three_items, Basis::Year(2026)).unwrap(),
            )
        })
        .collect();
    assert_eq!(started_shared_areas(&cat, &three_views), 3);
    let three_ins = member_insights(&cat, &three_views, true);
    assert!(!three_ins.strengths.is_empty());
    assert!(!three_ins.areas_to_grow.iter().any(|g| g == "Giving"));
}

#[test]
fn recent_stage_ups_badges_daily_verse_and_group_engagement() {
    let cat = seed();
    let now = datetime!(2026-12-13 14:00 UTC);
    let today = date!(2026 - 12 - 13);

    let events = vec![
        ev(
            "e1",
            "daniel",
            "pnp",
            None,
            date!(2026 - 10 - 01),
            now - Duration::days(45),
        ),
        ev(
            "e2",
            "daniel",
            "gw_event",
            None,
            date!(2026 - 12 - 10),
            now - Duration::days(3),
        ),
        ev(
            "e3",
            "hannah",
            "begin",
            Some("Begin 1"),
            date!(2026 - 12 - 11),
            now - Duration::days(2),
        ),
    ];

    let ups = recent_stage_ups(&cat, &events[..2], today, now, true);
    assert_eq!(ups.len(), 1);
    assert_eq!(ups[0].area_id, "goodworks");
    assert_eq!(ups[0].stage, 1);

    let daniel_items = replay(&events[..2]);
    let daniel_views: Vec<_> = cat
        .areas
        .iter()
        .map(|a| {
            (
                a.id.clone(),
                area_view(&cat, &a.id, &daniel_items, Basis::Year(2026)).unwrap(),
            )
        })
        .collect();
    let rhythm = personal_rhythm(&daniel_items, today);
    let badges = milestone_badges(&cat, &daniel_items, &daniel_views, Some(0), &rhythm, 1, 1);
    assert!(badges.iter().find(|b| b.id == "first_step").unwrap().earned);
    assert!(badges.iter().find(|b| b.id == "servant_heart").unwrap().earned);
    assert!(badges.iter().find(|b| b.id == "encourager").unwrap().earned);
    assert!(badges.iter().find(|b| b.id == "goal_keeper").unwrap().earned);

    let growing = where_growing(&cat, &daniel_views, true);
    assert_eq!(growing.len(), 2);

    assert!(daily_verse(&cat, today).is_some());
    assert_eq!(daily_verse(&cat, today), daily_verse(&cat, today));

    let eng = group_engagement(&["caleb", "daniel", "hannah"], &events, now);
    assert_eq!(eng.total_members, 3);
    assert_eq!(eng.active_30d, 2);
    assert_eq!(eng.active_7d, 2);
    assert_eq!(eng.rate_30d_pct, 67);
    assert_eq!(eng.entries_30d, 2);
    assert_eq!(eng.quiet_member_ids, vec!["caleb"]);
}
