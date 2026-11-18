//! The CG trend over the cycle (design 013).

use journey_core::*;
use time::macros::{date, datetime};
use time::{Date, OffsetDateTime};

fn seed() -> Catalogue {
    Catalogue::parse(SEED_CATALOGUE).expect("seed catalogue is valid")
}

fn member(id: &str, joined: Date) -> GroupMember {
    GroupMember { id: id.into(), joined }
}

fn logged(n: usize, who: &str, ty: &str, on: Date, at: OffsetDateTime) -> Event {
    Event {
        id: format!("e{n}"),
        item_id: format!("e{n}"),
        kind: EventKind::Submitted,
        subject_id: who.into(),
        actor_id: who.into(),
        source: Source::Member,
        activity_type: Some(ty.into()),
        value: None,
        occurred_on: Some(on),
        recorded_at: at,
        requires_confirmation: false,
        note: None,
        request_key: None,
    }
}

fn months() -> Vec<(YearMonth, OffsetDateTime)> {
    vec![
        (YearMonth { year: 2026, month: 9 }, datetime!(2026-09-30 23:59:59 UTC)),
        (YearMonth { year: 2026, month: 10 }, datetime!(2026-10-31 23:59:59 UTC)),
        (YearMonth { year: 2026, month: 11 }, datetime!(2026-11-18 12:00 UTC)),
    ]
}

#[test]
fn counts_entries_per_month_by_when_they_were_logged() {
    let cat = seed();
    let cg = [member("a", date!(2026 - 01 - 01)), member("b", date!(2026 - 01 - 01))];
    let events = vec![
        logged(
            1,
            "a",
            "gw_event",
            date!(2026 - 09 - 05),
            datetime!(2026-09-05 10:00 UTC),
        ),
        logged(
            2,
            "b",
            "gw_event",
            date!(2026 - 10 - 03),
            datetime!(2026-10-03 10:00 UTC),
        ),
        logged(
            3,
            "a",
            "gw_event",
            date!(2026 - 10 - 10),
            datetime!(2026-10-10 10:00 UTC),
        ),
        // Dated in September but logged in November: it shows up in November.
        logged(4, "b", "invite", date!(2026 - 09 - 20), datetime!(2026-11-02 10:00 UTC)),
    ];
    let trend = cg_trend(&cat, &cg, &events, &cat.cycle, &months());
    let logged: Vec<usize> = trend.iter().map(|m| m.logged).collect();
    assert_eq!(logged, [1, 2, 1]);
}

#[test]
fn growth_rises_as_the_cg_moves_up() {
    let cat = seed();
    let cg = [member("a", date!(2026 - 01 - 01)), member("b", date!(2026 - 01 - 01))];
    let events = vec![
        logged(
            1,
            "a",
            "gw_event",
            date!(2026 - 09 - 05),
            datetime!(2026-09-05 10:00 UTC),
        ),
        logged(
            2,
            "b",
            "gw_event",
            date!(2026 - 10 - 03),
            datetime!(2026-10-03 10:00 UTC),
        ),
    ];
    let trend = cg_trend(&cat, &cg, &events, &cat.cycle, &months());
    let gw = |i: usize| trend[i].areas.iter().find(|(id, _)| id == "goodworks").unwrap().1;
    assert!((gw(0) - 0.125).abs() < 1e-9, "one of two members at stage 1 of 4");
    assert!((gw(1) - 0.25).abs() < 1e-9, "both at stage 1 of 4");
    assert!(trend[1].growth.unwrap() > trend[0].growth.unwrap());
    assert_eq!(moved_up(&trend[0], &trend[1]), ["goodworks"]);
    assert!(moved_up(&trend[1], &trend[2]).is_empty());
}

#[test]
fn members_count_only_from_when_they_joined() {
    let cat = seed();
    let cg = [
        member("a", date!(2026 - 01 - 01)),
        member("late", date!(2026 - 10 - 15)),
    ];
    let events = vec![logged(
        1,
        "a",
        "gw_event",
        date!(2026 - 09 - 05),
        datetime!(2026-09-05 10:00 UTC),
    )];
    let trend = cg_trend(&cat, &cg, &events, &cat.cycle, &months());
    let gw = |i: usize| trend[i].areas.iter().find(|(id, _)| id == "goodworks").unwrap().1;
    assert!((gw(0) - 0.25).abs() < 1e-9, "September: only 'a' was in the CG");
    assert!(
        (gw(1) - 0.125).abs() < 1e-9,
        "October: the late joiner is there, at the start"
    );
}

#[test]
fn an_entry_counts_from_when_it_was_confirmed() {
    let cat = seed();
    let cg = [member("a", date!(2026 - 01 - 01))];
    let mut submitted = logged(1, "a", "gospel", date!(2026 - 09 - 05), datetime!(2026-09-05 10:00 UTC));
    submitted.requires_confirmation = true;
    let mut verse = logged(2, "a", "verse", date!(2026 - 09 - 05), datetime!(2026-09-05 10:00 UTC));
    verse.value = Some("John 3:16".into());
    submitted.value = Some("Mark".into());
    let mut verse2 = logged(3, "a", "verse", date!(2026 - 09 - 05), datetime!(2026-09-05 10:00 UTC));
    verse2.value = Some("Psalm 23:1".into());
    let confirm = Event {
        id: "c1".into(),
        item_id: "e1".into(),
        kind: EventKind::Confirmed,
        subject_id: "a".into(),
        actor_id: "cgl".into(),
        source: Source::Cgl,
        activity_type: None,
        value: None,
        occurred_on: None,
        recorded_at: datetime!(2026-10-09 10:00 UTC),
        requires_confirmation: false,
        note: None,
        request_key: None,
    };
    let trend = cg_trend(&cat, &cg, &[submitted, verse, verse2, confirm], &cat.cycle, &months());
    let word = |i: usize| trend[i].areas.iter().find(|(id, _)| id == "word").unwrap().1;
    assert_eq!(word(0), 0.0, "September: the gospel was still waiting");
    assert!((word(1) - 0.25).abs() < 1e-9, "October: confirmed, so Word stage 1");
}
