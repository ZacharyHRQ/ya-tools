//! Worked examples for design 004 (docs/designs/004-activity-log.md, item 8).
//! Written before the implementation. Protected by .claude/protected-paths:
//! change the implementation, not these tests, unless the spec changes.

use journey_core::*;
use time::macros::{date, datetime};
use time::{Date, Duration, OffsetDateTime};

const DANIEL: &str = "daniel";
const GRACE: &str = "grace"; // Daniel's CGL
const PRIYA: &str = "priya"; // another member of Grace's CG
const OTHER_CGL: &str = "olivia"; // leads a different CG

fn seed() -> Catalogue {
    Catalogue::parse(SEED_CATALOGUE).expect("seed catalogue is valid")
}

/// Builds an append-only event log the way the Worker would.
struct Log {
    cat: Catalogue,
    events: Vec<Event>,
    n: i64,
}

impl Log {
    fn new() -> Self {
        Log {
            cat: seed(),
            events: Vec::new(),
            n: 0,
        }
    }

    fn now(&mut self) -> OffsetDateTime {
        self.n += 1;
        datetime!(2026-10-01 0:00 UTC) + Duration::minutes(self.n)
    }

    fn submit(&mut self, subject: &str, actor: &str, source: Source, ty: &str, value: &str, on: Date) -> String {
        let requires = self
            .cat
            .activity_type(ty)
            .expect("known activity type")
            .needs_confirming;
        self.submit_with_flag(subject, actor, source, ty, value, on, requires)
    }

    #[allow(clippy::too_many_arguments)]
    fn submit_with_flag(
        &mut self,
        subject: &str,
        actor: &str,
        source: Source,
        ty: &str,
        value: &str,
        on: Date,
        requires_confirmation: bool,
    ) -> String {
        let recorded_at = self.now();
        let id = format!("e{}", self.n);
        self.events.push(Event {
            id: id.clone(),
            item_id: id.clone(),
            kind: EventKind::Submitted,
            subject_id: subject.into(),
            actor_id: actor.into(),
            source,
            activity_type: Some(ty.into()),
            value: if value.is_empty() { None } else { Some(value.into()) },
            occurred_on: Some(on),
            recorded_at,
            requires_confirmation,
            note: None,
            request_key: Some(format!("k{}", self.n)),
        });
        id
    }

    /// Member logs for themselves.
    fn member(&mut self, who: &str, ty: &str, value: &str, on: Date) -> String {
        self.submit(who, who, Source::Member, ty, value, on)
    }

    /// CGL logs (for a member or for themselves).
    fn cgl(&mut self, subject: &str, ty: &str, value: &str, on: Date) -> String {
        self.submit(subject, GRACE, Source::Cgl, ty, value, on)
    }

    fn act(&mut self, item: &str, kind: EventKind, by: &str, note: Option<&str>) {
        let recorded_at = self.now();
        let subject = self
            .events
            .iter()
            .find(|e| e.item_id == item)
            .unwrap()
            .subject_id
            .clone();
        self.events.push(Event {
            id: format!("e{}", self.n),
            item_id: item.into(),
            kind,
            subject_id: subject,
            actor_id: by.into(),
            source: Source::Cgl,
            activity_type: None,
            value: None,
            occurred_on: None,
            recorded_at,
            requires_confirmation: false,
            note: note.map(Into::into),
            request_key: None,
        });
    }

    fn confirm(&mut self, item: &str) {
        self.act(item, EventKind::Confirmed, GRACE, None);
    }

    fn items_of(&self, subject: &str) -> Vec<Item> {
        replay(&self.events)
            .into_iter()
            .filter(|i| i.subject_id == subject)
            .collect()
    }

    fn item(&self, id: &str) -> Item {
        replay(&self.events)
            .into_iter()
            .find(|i| i.id == id)
            .expect("item exists")
    }

    fn view(&self, subject: &str, area: &str) -> AreaView {
        area_view(&self.cat, area, &self.items_of(subject), Basis::Year(2026)).expect("known area")
    }

    fn stage(&self, subject: &str, area: &str) -> u8 {
        match self.view(subject, area) {
            AreaView::Stages { stage, .. } => stage,
            other => panic!("{area} is not a staged area: {other:?}"),
        }
    }
}

// ------------------------------------------------------------------ catalogue

#[test]
fn seed_catalogue_parses_with_ten_areas() {
    let cat = seed();
    assert_eq!(cat.areas.len(), 10);
    assert!(cat.activity_type("gospel").unwrap().needs_confirming);
    assert!(cat.activity_type("verse").unwrap().needs_confirming);
    assert!(!cat.activity_type("pnp").unwrap().needs_confirming);
    assert!(!cat.activity_type("gave").unwrap().needs_confirming);
    assert!(!cat.giving_visible_to_cgl);
}

const MINIMAL: &str = r#"
[[areas]]
id = "prayer"
name = "Prayer"
display = { kind = "count", activity_type = "pnp", label = "PnP" }

[[activity_types]]
id = "pnp"
area = "prayer"
label = "Attended PnP"
"#;

fn staged_area(rules: [&str; 4]) -> String {
    let mut s = String::from("\n[[areas]]\nid = \"word\"\nname = \"Word\"\ndisplay = { kind = \"stages\" }\n");
    for r in rules {
        s.push_str("\n[[areas.stages]]\nnext_step = \"x\"\n");
        if !r.is_empty() {
            s.push_str(&format!("rule = {r}\n"));
        }
    }
    s
}

#[test]
fn minimal_catalogue_parses() {
    Catalogue::parse(MINIMAL).expect("minimal catalogue is valid");
}

#[test]
fn rule_naming_unknown_type_is_rejected() {
    let bad = format!(
        "{MINIMAL}{}",
        staged_area([r#"{ count = { type = "nope", n = 1 } }"#, "", "", ""])
    );
    assert!(Catalogue::parse(&bad).is_err());
}

#[test]
fn activity_type_in_unknown_area_is_rejected() {
    let bad = format!("{MINIMAL}\n[[activity_types]]\nid = \"x\"\narea = \"nowhere\"\nlabel = \"X\"\n");
    assert!(Catalogue::parse(&bad).is_err());
}

#[test]
fn duplicate_ids_are_rejected() {
    let bad = format!("{MINIMAL}\n[[activity_types]]\nid = \"pnp\"\narea = \"prayer\"\nlabel = \"Again\"\n");
    assert!(Catalogue::parse(&bad).is_err());
}

#[test]
fn defined_stage_after_undefined_stage_is_rejected() {
    let bad = format!(
        "{MINIMAL}{}",
        staged_area([
            r#"{ count = { type = "pnp", n = 1 } }"#,
            "",
            r#"{ count = { type = "pnp", n = 3 } }"#,
            ""
        ])
    );
    assert!(Catalogue::parse(&bad).is_err());
}

#[test]
fn staged_area_needs_four_stages() {
    let mut three = staged_area([r#"{ count = { type = "pnp", n = 1 } }"#, "", "", ""]);
    let cut = three.rfind("[[areas.stages]]").unwrap();
    three.truncate(cut);
    assert!(Catalogue::parse(&format!("{MINIMAL}{three}")).is_err());
}

// ------------------------------------------------------------------ stages

#[test]
fn nothing_logged_is_stage_zero_with_a_first_step() {
    let log = Log::new();
    match log.view(DANIEL, "word") {
        AreaView::Stages {
            stage,
            next_step,
            being_defined,
            ..
        } => {
            assert_eq!(stage, 0);
            assert_eq!(next_step.as_deref(), Some("Read 1 gospel and memorise 2 verses"));
            assert!(!being_defined);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn word_stage_one_then_two() {
    let mut log = Log::new();
    let id = log.member(DANIEL, "gospel", "Mark", date!(2026 - 03 - 02));
    log.confirm(&id);
    for v in ["John 3:16", "Psalm 23:1"] {
        let id = log.member(DANIEL, "verse", v, date!(2026 - 04 - 01));
        log.confirm(&id);
    }
    assert_eq!(log.stage(DANIEL, "word"), 1);

    for g in ["Matthew", "Luke", "John"] {
        let id = log.member(DANIEL, "gospel", g, date!(2026 - 05 - 01));
        log.confirm(&id);
    }
    for v in ["Romans 12:1", "Joshua 1:9"] {
        let id = log.member(DANIEL, "verse", v, date!(2026 - 06 - 01));
        log.confirm(&id);
    }
    assert_eq!(log.stage(DANIEL, "word"), 2);
    match log.view(DANIEL, "word") {
        AreaView::Stages { progress, .. } => {
            assert!(progress.contains("4 gospels"), "{progress}");
            assert!(progress.contains("4 verses"), "{progress}");
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn same_verse_twice_counts_once() {
    let mut log = Log::new();
    let a = log.member(DANIEL, "gospel", "Mark", date!(2026 - 03 - 02));
    log.confirm(&a);
    for v in ["Romans 12:1", "  romans   12:1 "] {
        let id = log.member(DANIEL, "verse", v, date!(2026 - 03 - 03));
        log.confirm(&id);
    }
    assert_eq!(
        log.stage(DANIEL, "word"),
        0,
        "one distinct verse is not enough for stage 1"
    );
}

#[test]
fn pending_does_not_count_until_confirmed() {
    let mut log = Log::new();
    let g = log.member(DANIEL, "gospel", "Mark", date!(2026 - 03 - 02));
    let v1 = log.member(DANIEL, "verse", "John 3:16", date!(2026 - 03 - 02));
    let v2 = log.member(DANIEL, "verse", "Psalm 23:1", date!(2026 - 03 - 02));
    assert_eq!(log.item(&v1).state, ItemState::Pending);
    assert_eq!(log.stage(DANIEL, "word"), 0);
    for id in [&g, &v1, &v2] {
        log.confirm(id);
    }
    assert_eq!(log.item(&v1).state, ItemState::Counts);
    assert_eq!(log.item(&v1).confirmed_by.as_deref(), Some(GRACE));
    assert_eq!(log.stage(DANIEL, "word"), 1);
}

#[test]
fn cgl_entered_items_count_immediately() {
    let mut log = Log::new();
    let id = log.cgl(DANIEL, "verse", "John 3:16", date!(2026 - 03 - 02));
    let it = log.item(&id);
    assert_eq!(it.state, ItemState::Counts);
    assert_eq!(it.entered_by, GRACE);
    assert_eq!(it.subject_id, DANIEL);

    // The CGL's own entries also count immediately.
    let own = log.cgl(GRACE, "gospel", "John", date!(2026 - 03 - 02));
    assert_eq!(log.item(&own).state, ItemState::Counts);
}

#[test]
fn items_without_confirmation_count_immediately() {
    let mut log = Log::new();
    let id = log.member(DANIEL, "pnp", "", date!(2026 - 02 - 06));
    assert_eq!(log.item(&id).state, ItemState::Counts);
}

#[test]
fn lets_chat_stays_pending_with_note_and_can_be_confirmed_later() {
    let mut log = Log::new();
    let id = log.member(DANIEL, "verse", "Romans 12:1", date!(2026 - 09 - 28));
    log.act(
        &id,
        EventKind::ChatRequested,
        GRACE,
        Some("Let's chat about this one at CG."),
    );
    let it = log.item(&id);
    assert_eq!(it.state, ItemState::LetsChat);
    let note = it.chat_note.expect("note kept");
    assert_eq!(note.by, GRACE);
    assert_eq!(note.text, "Let's chat about this one at CG.");
    log.confirm(&id);
    assert_eq!(log.item(&id).state, ItemState::Counts);
}

#[test]
fn flag_stored_at_log_time_is_what_counts() {
    // The verse type later changes from "no confirming" to "needs confirming".
    // Items keep the flag they were logged with, so history isn't rewritten.
    let mut log = Log::new();
    let before = log.submit_with_flag(
        DANIEL,
        DANIEL,
        Source::Member,
        "verse",
        "John 3:16",
        date!(2026 - 02 - 01),
        false,
    );
    let after = log.submit_with_flag(
        DANIEL,
        DANIEL,
        Source::Member,
        "verse",
        "Psalm 23:1",
        date!(2026 - 03 - 01),
        true,
    );
    assert_eq!(log.item(&before).state, ItemState::Counts);
    assert_eq!(log.item(&after).state, ItemState::Pending);
}

#[test]
fn voided_entry_stops_counting_and_stays_in_history() {
    let mut log = Log::new();
    let a = log.member(DANIEL, "pnp", "", date!(2026 - 10 - 02));
    let b = log.member(DANIEL, "pnp", "", date!(2026 - 10 - 02));
    log.act(&b, EventKind::Voided, DANIEL, Some("Logged twice by mistake"));
    let items = log.items_of(DANIEL);
    assert_eq!(items.len(), 2, "voided item stays in history");
    let voided = log.item(&b);
    assert_eq!(voided.state, ItemState::Voided);
    let why = voided.voided.expect("void reason kept");
    assert_eq!(why.by, DANIEL);
    assert_eq!(why.text, "Logged twice by mistake");
    assert_eq!(log.item(&a).state, ItemState::Counts);
    assert_eq!(log.stage(DANIEL, "prayer"), 1);
}

#[test]
fn withdrawn_item_counts_for_nothing() {
    let mut log = Log::new();
    let id = log.member(DANIEL, "verse", "John 3:16", date!(2026 - 02 - 01));
    log.act(&id, EventKind::Withdrawn, DANIEL, None);
    assert_eq!(log.item(&id).state, ItemState::Withdrawn);
}

#[test]
fn good_works_one_of() {
    let mut log = Log::new();
    log.member(DANIEL, "bc_project", "", date!(2026 - 05 - 01));
    log.member(DANIEL, "gw_event", "", date!(2026 - 05 - 02));
    assert_eq!(
        log.stage(DANIEL, "goodworks"),
        1,
        "stage 2 needs 2 events, so the BC project can't jump ahead"
    );
    log.member(DANIEL, "gw_event", "", date!(2026 - 06 - 02));
    assert_eq!(
        log.stage(DANIEL, "goodworks"),
        4,
        "2 events + 1 BC project meets stages 1–4"
    );

    let mut log = Log::new();
    for d in [date!(2026 - 03 - 14), date!(2026 - 06 - 13), date!(2026 - 09 - 19)] {
        log.member(PRIYA, "gw_event", "", d);
    }
    assert_eq!(log.stage(PRIYA, "goodworks"), 4);
}

#[test]
fn word_stage_three_needs_other_books() {
    let mut log = Log::new();
    for g in ["Matthew", "Mark", "Luke", "John"] {
        log.cgl(DANIEL, "gospel", g, date!(2026 - 02 - 01));
    }
    for v in ["a 1:1", "b 1:1", "c 1:1", "d 1:1", "e 1:1", "f 1:1"] {
        log.cgl(DANIEL, "verse", v, date!(2026 - 02 - 01));
    }
    assert_eq!(log.stage(DANIEL, "word"), 2);
    log.member(DANIEL, "book", "Acts", date!(2026 - 03 - 01));
    log.member(DANIEL, "book", "Ruth", date!(2026 - 03 - 01));
    assert_eq!(log.stage(DANIEL, "word"), 3);
}

#[test]
fn mentoring_needs_begin_one_first() {
    let mut log = Log::new();
    log.member(DANIEL, "begin", "Begin 2", date!(2026 - 03 - 01));
    log.member(DANIEL, "begin", "Begin 3", date!(2026 - 04 - 01));
    assert_eq!(log.stage(DANIEL, "mentoring"), 0);
    log.member(DANIEL, "begin", "Begin 1", date!(2026 - 05 - 01));
    assert_eq!(log.stage(DANIEL, "mentoring"), 3);
}

#[test]
fn equipping_stops_where_stages_are_still_being_defined() {
    let cat = Catalogue::parse(&format!(
        "{MINIMAL}\n{}",
        staged_area([
            r#"{ count = { type = "pnp", n = 1 } }"#,
            r#"{ count = { type = "pnp", n = 3 } }"#,
            "",
            "",
        ])
    ))
    .unwrap();
    let mut log = Log::new();
    for day in 1..=5 {
        log.member(
            DANIEL,
            "pnp",
            "",
            Date::from_calendar_date(2026, time::Month::March, day).unwrap(),
        );
    }
    match area_view(&cat, "word", &log.items_of(DANIEL), Basis::Year(2026)) {
        Some(AreaView::Stages {
            stage, being_defined, ..
        }) => {
            assert_eq!(stage, 2);
            assert!(being_defined, "the next stage has no rule yet");
        }
        other => panic!("unexpected {other:?}"),
    }

    // Seed Equipping now defines all 4 stages.
    let mut seed_log = Log::new();
    for day in 1..=10 {
        seed_log.member(
            DANIEL,
            "lesson",
            "Foundations",
            Date::from_calendar_date(2026, time::Month::March, day).unwrap(),
        );
    }
    seed_log.member(DANIEL, "equipping_module", "Foundations", date!(2026 - 03 - 15));
    assert_eq!(seed_log.stage(DANIEL, "equipping"), 4);
}

#[test]
fn serving_uses_values() {
    let mut log = Log::new();
    log.member(DANIEL, "served", "CG", date!(2026 - 04 - 05));
    assert_eq!(log.stage(DANIEL, "serving"), 0);
    log.member(DANIEL, "served", "Zone", date!(2026 - 06 - 14));
    assert_eq!(log.stage(DANIEL, "serving"), 1);
}

#[test]
fn membership_stages_follow_baptism() {
    // Domain §2 (2026-11-30): Stage 1 needs nothing; Stages 2–4 need baptism.
    let mut log = Log::new();
    assert_eq!(log.stage(DANIEL, "membership"), 1);
    log.member(DANIEL, "baptised", "", date!(2026 - 04 - 05));
    assert_eq!(log.stage(DANIEL, "membership"), 4);
}

// ------------------------------------------------------------------ giving

#[test]
fn giving_uses_the_years_average_band() {
    // Domain §6 (2026-12-04): bands score 2.5 / 6 / 8 / 10; Stage 2 needs an
    // average of at least 5, Stage 3 at least 7, Stage 4 at least 10.
    let mut log = Log::new();
    log.member(DANIEL, "gave", "<5% of income", date!(2026 - 01 - 15));
    assert_eq!(log.stage(DANIEL, "giving"), 1, "any band this year");

    let wrong = log.member(DANIEL, "gave", "≥10% of income", date!(2026 - 02 - 01));
    log.act(&wrong, EventKind::Voided, DANIEL, Some("Logged by mistake"));
    assert_eq!(log.stage(DANIEL, "giving"), 1, "voided entry is not averaged");

    log.member(DANIEL, "gave", "7–9% of income", date!(2026 - 03 - 15));
    assert_eq!(log.stage(DANIEL, "giving"), 2, "(2.5 + 8) / 2 = 5.25");

    log.member(DANIEL, "gave", "≥10% of income", date!(2026 - 04 - 15));
    log.member(DANIEL, "gave", "≥10% of income", date!(2026 - 05 - 15));
    assert_eq!(log.stage(DANIEL, "giving"), 3, "(2.5 + 8 + 10 + 10) / 4 = 7.6");

    log.member(PRIYA, "gave", "≥10% of income", date!(2026 - 06 - 01));
    assert_eq!(log.stage(PRIYA, "giving"), 4, "an average of 10");
}

#[test]
fn giving_never_waits_for_confirmation() {
    let mut log = Log::new();
    let id = log.member(DANIEL, "gave", "5–7% of income", date!(2026 - 10 - 01));
    assert_eq!(log.item(&id).state, ItemState::Counts);
}

// ------------------------------------------------------------------ last updated

#[test]
fn last_updated_is_latest_submission_for_that_member() {
    let mut log = Log::new();
    assert_eq!(last_updated(&log.events, DANIEL), None);
    log.member(DANIEL, "pnp", "", date!(2026 - 02 - 06));
    let id = log.cgl(DANIEL, "pnp", "", date!(2026 - 03 - 06));
    log.member(PRIYA, "pnp", "", date!(2026 - 04 - 06));
    let expected = log.events.iter().find(|e| e.id == id).unwrap().recorded_at;
    log.confirm(&id); // not a submission, doesn't move "last updated"
    assert_eq!(last_updated(&log.events, DANIEL), Some(expected));
}

// ------------------------------------------------------------------ state machine

#[test]
fn state_machine_allows_only_the_designed_moves() {
    use EventKind as K;
    use ItemState as S;
    let allowed = [
        (S::Pending, K::Confirmed, S::Counts),
        (S::Pending, K::ChatRequested, S::LetsChat),
        (S::Pending, K::Withdrawn, S::Withdrawn),
        (S::LetsChat, K::Confirmed, S::Counts),
        (S::LetsChat, K::ChatRequested, S::LetsChat),
        (S::LetsChat, K::Withdrawn, S::Withdrawn),
        (S::Counts, K::Voided, S::Voided),
    ];
    let states = [S::Pending, S::LetsChat, S::Counts, S::Withdrawn, S::Voided];
    let kinds = [K::Submitted, K::Confirmed, K::ChatRequested, K::Withdrawn, K::Voided];
    for s in states {
        for k in kinds {
            let expected = allowed
                .iter()
                .find(|(a, b, _)| *a == s && *b == k)
                .map(|(_, _, to)| *to);
            assert_eq!(next_state(s, k).ok(), expected, "{s:?} + {k:?}");
        }
    }
}

#[test]
fn replay_ignores_moves_that_are_not_allowed() {
    let mut log = Log::new();
    let id = log.member(DANIEL, "verse", "John 3:16", date!(2026 - 02 - 01));
    log.act(&id, EventKind::Withdrawn, DANIEL, None);
    log.confirm(&id); // arrived after the withdraw: must not resurrect it
    assert_eq!(log.item(&id).state, ItemState::Withdrawn);
}

// ------------------------------------------------------------------ access

fn member(id: &str) -> (Actor, Scope) {
    (
        Actor {
            person_id: id.into(),
            role: Role::Member,
        },
        Scope { leads: vec![] },
    )
}

fn grace() -> (Actor, Scope) {
    (
        Actor {
            person_id: GRACE.into(),
            role: Role::Cgl,
        },
        Scope {
            leads: vec![DANIEL.into(), PRIYA.into()],
        },
    )
}

fn other_cgl() -> (Actor, Scope) {
    (
        Actor {
            person_id: OTHER_CGL.into(),
            role: Role::Cgl,
        },
        Scope {
            leads: vec!["someone-else".into()],
        },
    )
}

fn former_cgl() -> (Actor, Scope) {
    // Grace after stepping down: still a CGL elsewhere, no longer leads Daniel.
    (
        Actor {
            person_id: GRACE.into(),
            role: Role::Cgl,
        },
        Scope { leads: vec![] },
    )
}

#[test]
fn access_matrix() {
    let mut log = Log::new();
    let cat = seed();
    let pending = log.member(DANIEL, "verse", "John 3:16", date!(2026 - 02 - 01));
    let counted = log.member(DANIEL, "pnp", "", date!(2026 - 02 - 06));
    let by_cgl = log.cgl(DANIEL, "pnp", "", date!(2026 - 03 - 06));
    let pending = log.item(&pending);
    let counted = log.item(&counted);
    let by_cgl = log.item(&by_cgl);

    let can_ =
        |who: &(Actor, Scope), action: Action, item: Option<&Item>| can(&who.0, &who.1, action, DANIEL, item, &cat);
    let daniel = member(DANIEL);
    let priya = member(PRIYA);
    let grace = grace();

    // Daniel, on his own journey.
    assert!(can_(&daniel, Action::ViewJourney, None));
    assert!(can_(&daniel, Action::ViewGiving, None));
    assert!(can_(&daniel, Action::Log, None));
    assert!(can_(&daniel, Action::Withdraw, Some(&pending)));
    assert!(
        !can_(&daniel, Action::Withdraw, Some(&counted)),
        "only pending items can be withdrawn"
    );
    assert!(can_(&daniel, Action::Void, Some(&counted)));
    assert!(
        !can_(&daniel, Action::Void, Some(&pending)),
        "pending items are withdrawn, not voided"
    );
    assert!(
        !can_(&daniel, Action::Void, Some(&by_cgl)),
        "members void only entries they entered"
    );
    assert!(!can_(&daniel, Action::Confirm, Some(&pending)));
    assert!(!can_(&daniel, Action::Chat, Some(&pending)));

    // Grace, Daniel's CGL.
    assert!(can_(&grace, Action::ViewJourney, None));
    assert!(!can_(&grace, Action::ViewGiving, None), "giving_visible_to_cgl is off");
    assert!(can_(&grace, Action::Log, None));
    assert!(can_(&grace, Action::Confirm, Some(&pending)));
    assert!(can_(&grace, Action::Chat, Some(&pending)));
    assert!(!can_(&grace, Action::Confirm, Some(&counted)), "already counts");
    assert!(can_(&grace, Action::Void, Some(&counted)));
    assert!(can_(&grace, Action::Void, Some(&by_cgl)));
    assert!(
        !can_(&grace, Action::Withdraw, Some(&pending)),
        "only the member withdraws"
    );

    // Everyone else is refused everything.
    for who in [&priya, &other_cgl(), &former_cgl()] {
        for action in [Action::ViewJourney, Action::ViewGiving, Action::Log] {
            assert!(!can_(who, action, None), "{:?} {action:?}", who.0.person_id);
        }
        for action in [Action::Withdraw, Action::Void, Action::Confirm, Action::Chat] {
            assert!(!can_(who, action, Some(&pending)), "{:?} {action:?}", who.0.person_id);
            assert!(!can_(who, action, Some(&counted)), "{:?} {action:?}", who.0.person_id);
        }
    }
}

#[test]
fn cgl_cannot_confirm_their_own_items() {
    let mut log = Log::new();
    let cat = seed();
    // Grace logged as a member would (e.g. via import of her own journey): still never self-confirmed.
    let id = log.submit(
        GRACE,
        GRACE,
        Source::Member,
        "verse",
        "John 3:16",
        date!(2026 - 02 - 01),
    );
    let it = log.item(&id);
    let (actor, scope) = grace();
    assert!(!can(&actor, &scope, Action::Confirm, GRACE, Some(&it), &cat));
}

#[test]
fn item_must_belong_to_the_subject() {
    let mut log = Log::new();
    let cat = seed();
    let priyas = log.member(PRIYA, "pnp", "", date!(2026 - 02 - 06));
    let it = log.item(&priyas);
    let (actor, scope) = member(DANIEL);
    // Daniel asks to void "his" item, but it belongs to Priya.
    assert!(!can(&actor, &scope, Action::Void, DANIEL, Some(&it), &cat));
}

#[test]
fn cgl_sees_giving_when_the_flag_is_on() {
    let text = SEED_CATALOGUE.replace("giving_visible_to_cgl = false", "giving_visible_to_cgl = true");
    let cat = Catalogue::parse(&text).unwrap();
    let (actor, scope) = grace();
    assert!(can(&actor, &scope, Action::ViewGiving, DANIEL, None, &cat));
}
