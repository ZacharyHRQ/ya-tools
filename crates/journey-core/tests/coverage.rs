//! Branches the worked examples don't reach, found by the slice 2 verifier.

use journey_core::*;
use time::macros::{date, datetime};
use time::{Date, Duration};

const DANIEL: &str = "daniel";
const GRACE: &str = "grace";

fn seed() -> Catalogue {
    Catalogue::parse(SEED_CATALOGUE).expect("seed catalogue is valid")
}

fn submitted(n: i64, subject: &str, actor: &str, source: Source, ty: &str, value: Option<&str>, on: Date) -> Event {
    let id = format!("e{n}");
    Event {
        id: id.clone(),
        item_id: id,
        kind: EventKind::Submitted,
        subject_id: subject.into(),
        actor_id: actor.into(),
        source,
        activity_type: Some(ty.into()),
        value: value.map(Into::into),
        occurred_on: Some(on),
        recorded_at: datetime!(2026-10-01 0:00 UTC) + Duration::minutes(n),
        requires_confirmation: seed().activity_type(ty).is_some_and(|t| t.needs_confirming),
        note: None,
        request_key: None,
    }
}

fn follow_up(n: i64, item: &str, kind: EventKind, by: &str) -> Event {
    Event {
        id: format!("e{n}"),
        item_id: item.into(),
        kind,
        subject_id: DANIEL.into(),
        actor_id: by.into(),
        source: Source::Cgl,
        activity_type: None,
        value: None,
        occurred_on: None,
        recorded_at: datetime!(2026-10-01 0:00 UTC) + Duration::minutes(n),
        requires_confirmation: false,
        note: Some("note".into()),
        request_key: None,
    }
}

fn member_log(entries: &[(&str, Option<&str>)]) -> Vec<Item> {
    let events: Vec<Event> = entries
        .iter()
        .enumerate()
        .map(|(n, (ty, v))| submitted(n as i64, DANIEL, DANIEL, Source::Member, ty, *v, date!(2026 - 05 - 01)))
        .collect();
    replay(&events)
}

fn stage(items: &[Item], area: &str) -> u8 {
    let cat = seed();
    match area_view(&cat, area, items, Basis::Year(2026)) {
        Some(AreaView::Stages { stage, .. }) => stage,
        other => panic!("{other:?}"),
    }
}

// ------------------------------------------------------------------ confirm all

#[test]
fn confirm_all_takes_pending_items_only() {
    let events = vec![
        submitted(
            1,
            DANIEL,
            DANIEL,
            Source::Member,
            "verse",
            Some("John 3:16"),
            date!(2026 - 09 - 01),
        ),
        submitted(
            2,
            DANIEL,
            DANIEL,
            Source::Member,
            "verse",
            Some("Psalm 23:1"),
            date!(2026 - 09 - 02),
        ),
        submitted(
            3,
            DANIEL,
            DANIEL,
            Source::Member,
            "gospel",
            Some("Mark"),
            date!(2026 - 09 - 03),
        ),
        submitted(4, DANIEL, DANIEL, Source::Member, "pnp", None, date!(2026 - 09 - 04)),
        submitted(
            5,
            "priya",
            "priya",
            Source::Member,
            "verse",
            Some("Micah 6:8"),
            date!(2026 - 09 - 05),
        ),
        follow_up(6, "e2", EventKind::ChatRequested, GRACE),
    ];
    let items = replay(&events);
    let ids: Vec<&str> = confirm_all_candidates(&items, DANIEL)
        .iter()
        .map(|i| i.id.as_str())
        .collect();
    assert_eq!(
        ids,
        ["e1", "e3"],
        "skips the 'let's chat' verse, counted PnP and other members"
    );
}

// ------------------------------------------------------------------ access branches

fn grace() -> (Actor, Scope) {
    (
        Actor {
            person_id: GRACE.into(),
            role: Role::Cgl,
        },
        Scope {
            leads: vec![DANIEL.into()],
        },
    )
}

#[test]
fn item_actions_need_an_item() {
    let cat = seed();
    let (g, gs) = grace();
    let d = Actor {
        person_id: DANIEL.into(),
        role: Role::Member,
    };
    for action in [Action::Withdraw, Action::Void] {
        assert!(!can(&d, &Scope::default(), action, DANIEL, None, &cat), "{action:?}");
    }
    for action in [Action::Confirm, Action::Chat, Action::Void] {
        assert!(!can(&g, &gs, action, DANIEL, None, &cat), "{action:?}");
    }
}

#[test]
fn lets_chat_items_can_be_withdrawn_confirmed_or_noted_again() {
    let cat = seed();
    let events = vec![
        submitted(
            1,
            DANIEL,
            DANIEL,
            Source::Member,
            "verse",
            Some("John 3:16"),
            date!(2026 - 09 - 01),
        ),
        follow_up(2, "e1", EventKind::ChatRequested, GRACE),
        submitted(3, DANIEL, DANIEL, Source::Member, "pnp", None, date!(2026 - 09 - 04)),
    ];
    let items = replay(&events);
    let chat = &items[0];
    let counted = &items[1];
    let (g, gs) = grace();
    let d = Actor {
        person_id: DANIEL.into(),
        role: Role::Member,
    };
    assert!(can(&d, &Scope::default(), Action::Withdraw, DANIEL, Some(chat), &cat));
    assert!(can(&g, &gs, Action::Confirm, DANIEL, Some(chat), &cat));
    assert!(can(&g, &gs, Action::Chat, DANIEL, Some(chat), &cat));
    assert!(
        !can(&g, &gs, Action::Chat, DANIEL, Some(counted), &cat),
        "nothing to chat about once it counts"
    );
}

#[test]
fn member_cannot_withdraw_what_the_cgl_entered() {
    let cat = seed();
    // A CGL entry recorded with source Member would wait; Daniel still can't withdraw it.
    let events = vec![submitted(
        1,
        DANIEL,
        GRACE,
        Source::Member,
        "verse",
        Some("John 3:16"),
        date!(2026 - 09 - 01),
    )];
    let items = replay(&events);
    assert_eq!(items[0].state, ItemState::Pending);
    let d = Actor {
        person_id: DANIEL.into(),
        role: Role::Member,
    };
    assert!(!can(
        &d,
        &Scope::default(),
        Action::Withdraw,
        DANIEL,
        Some(&items[0]),
        &cat
    ));
}

#[test]
fn leads_without_the_cgl_role_grant_nothing() {
    let cat = seed();
    let events = vec![submitted(
        1,
        DANIEL,
        DANIEL,
        Source::Member,
        "verse",
        Some("John 3:16"),
        date!(2026 - 09 - 01),
    )];
    let items = replay(&events);
    let not_a_cgl = Actor {
        person_id: "priya".into(),
        role: Role::Member,
    };
    let wrongly_filled = Scope {
        leads: vec![DANIEL.into()],
    };
    for action in [
        Action::ViewJourney,
        Action::Log,
        Action::Confirm,
        Action::Chat,
        Action::Void,
    ] {
        assert!(
            !can(&not_a_cgl, &wrongly_filled, action, DANIEL, Some(&items[0]), &cat),
            "{action:?}"
        );
    }
}

// ------------------------------------------------------------------ rule kinds

#[test]
fn one_of_can_be_false() {
    // Good Works stage 3 = 3 events or 1 BC project: false with 2 events and no project.
    let items = member_log(&[("gw_event", None), ("gw_event", None)]);
    assert_eq!(stage(&items, "goodworks"), 2);
    let items = member_log(&[("gw_event", None), ("gw_event", None), ("gw_event", None)]);
    assert_eq!(stage(&items, "goodworks"), 4, "3 events meet stages 3 and 4");
}

#[test]
fn has_without_a_value_in_a_stage_rule() {
    let items = member_log(&[]);
    assert_eq!(stage(&items, "missions"), 0);
    let items = member_log(&[("beyond", None)]);
    assert_eq!(stage(&items, "missions"), 2, "Beyond Conference meets stages 1 and 2");
    let items = member_log(&[("beyond", None), ("trip", Some("Cambodia")), ("trip", Some("Batam"))]);
    assert_eq!(stage(&items, "missions"), 4);
}

#[test]
fn has_with_a_value_ignores_items_without_one() {
    let items = member_log(&[("begin", None)]);
    assert_eq!(stage(&items, "mentoring"), 0);
}

#[test]
fn distinct_ignores_items_without_a_value() {
    // "book" needs no confirming, so these entries count straight away.
    let items = member_log(&[("book", None), ("book", None), ("book", Some("Acts"))]);
    let cat = seed();
    match area_view(&cat, "word", &items, Basis::Year(2026)) {
        Some(AreaView::Stages { progress, .. }) => assert_eq!(progress, "0 gospels · 0 verses · 1 other book"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn evangelism_counts_invites() {
    let items = member_log(&[("invite", None), ("invite", None), ("invite", None)]);
    assert_eq!(
        stage(&items, "evangelism"),
        2,
        "stage 3 also needs an invited friend to join a CG"
    );
    let items = member_log(&[
        ("invite", None),
        ("invite", None),
        ("invite", None),
        ("invitee_joined", None),
    ]);
    assert_eq!(stage(&items, "evangelism"), 3);
    let items = member_log(&[("invitee_joined", None), ("invitee_joined", None)]);
    assert_eq!(stage(&items, "evangelism"), 0, "stage 1 still needs an invite");
}

#[test]
fn serving_progress_lists_places() {
    let cat = seed();
    let items = member_log(&[
        ("served", Some("Zone")),
        ("served", Some("zone")),
        ("served", Some("CG")),
    ]);
    match area_view(&cat, "serving", &items, Basis::Year(2026)) {
        Some(AreaView::Stages { progress, stage, .. }) => {
            assert_eq!(stage, 1);
            assert_eq!(progress, "Served in: Zone, CG");
        }
        other => panic!("{other:?}"),
    }
}

// ------------------------------------------------------------------ replay edge cases

#[test]
fn replay_drops_malformed_and_orphan_events() {
    let mut no_type = submitted(1, DANIEL, DANIEL, Source::Member, "pnp", None, date!(2026 - 09 - 01));
    no_type.activity_type = None;
    let orphan = follow_up(2, "missing", EventKind::Confirmed, GRACE);
    assert!(replay(&[no_type, orphan]).is_empty());
}

#[test]
fn import_and_admin_entries_count_immediately() {
    let events = vec![
        submitted(
            1,
            DANIEL,
            "importer",
            Source::Import,
            "verse",
            Some("John 3:16"),
            date!(2026 - 02 - 01),
        ),
        submitted(
            2,
            DANIEL,
            "admin",
            Source::Admin,
            "gospel",
            Some("Mark"),
            date!(2026 - 02 - 01),
        ),
    ];
    assert!(replay(&events).iter().all(|i| i.state == ItemState::Counts));
}

// ------------------------------------------------------------------ catalogue validation

fn seed_with(from: &str, to: &str) -> Result<Catalogue, CatalogueError> {
    assert!(SEED_CATALOGUE.contains(from), "test setup: {from:?} not in seed");
    Catalogue::parse(&SEED_CATALOGUE.replacen(from, to, 1))
}

#[test]
fn validation_rejects_bad_catalogues() {
    assert!(matches!(
        seed_with("blank = \"lamp\"", "blank = \"missing\""),
        Err(CatalogueError::InvalidQuizVerse { .. })
    ));
    assert!(matches!(
        seed_with(
            "{ has = { type = \"begin\", value = \"Begin 1\" } }",
            "{ has = { type = \"begin\", value = \"Begin1\" } }"
        ),
        Err(CatalogueError::UnknownValue { .. })
    ));
    assert!(matches!(
        seed_with(
            "rule = { count = { type = \"invite\", n = 1 } }",
            "rule = { one_of = [] }"
        ),
        Err(CatalogueError::EmptyGroup { .. })
    ));
    assert!(matches!(
        seed_with(
            "label = \"Invited a friend\"",
            "label = \"Invited a friend\"\nretired = true"
        ),
        Err(CatalogueError::RetiredType { .. })
    ));
    assert!(matches!(
        seed_with(
            "in_overall = false\ndisplay = { kind = \"stages\" }",
            "in_overall = false\ndisplay = { kind = \"yes_no\", activity_type = \"baptised\", yes = \"Baptised\", no = \"Not yet\" }"
        ),
        Err(CatalogueError::StagesNotAllowed { .. })
    ));
    assert!(matches!(
        seed_with(
            "{ average = { type = \"gave\", at_least = 10.0 } }",
            "{ average = { type = \"pnp\", at_least = 10.0 } }"
        ),
        Err(CatalogueError::NoScores { .. })
    ));
    assert!(matches!(
        seed_with("scores = [2.5, 6.0, 8.0, 10.0]", "scores = [2.5, 6.0, 8.0]"),
        Err(CatalogueError::ScoresMismatch { .. })
    ));
    assert!(matches!(
        seed_with(
            "[[stages]]\nname = \"Starting Out\"",
            "[[ignored]]\nname = \"Starting Out\""
        ),
        Err(CatalogueError::Toml(_))
    ));
    let three_stages = SEED_CATALOGUE.replacen(
        "[[stages]]\nname = \"Becoming a Multiplying Disciple\"\nline = \"Help others grow in faith and teach what you have learnt!\"\n",
        "",
        1,
    );
    assert!(matches!(
        Catalogue::parse(&three_stages),
        Err(CatalogueError::WrongStageInfoCount { found: 3 })
    ));
    assert!(matches!(
        seed_with(
            "member_only = true\nwindow = \"year\"",
            "member_only = true\nwindow = \"month\""
        ),
        Err(CatalogueError::Toml(_))
    ));
    assert!(matches!(Catalogue::parse("not = [valid"), Err(CatalogueError::Toml(_))));
}

#[test]
fn errors_explain_themselves() {
    let e = seed_with("blank = \"lamp\"", "blank = \"missing\"").unwrap_err();
    assert_eq!(
        e.to_string(),
        "quiz verse \"Psalm 119:105\" must have text containing its blank keyword"
    );
}
