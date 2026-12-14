use journey_core::*;
use time::macros::{date, datetime};

fn seed() -> Catalogue {
    Catalogue::parse(SEED_CATALOGUE).expect("seed catalogue is valid")
}

fn submitted(id: &str, subject: &str, actor: &str, source: Source, ty: &str) -> Event {
    Event {
        id: id.into(),
        item_id: id.into(),
        kind: EventKind::Submitted,
        subject_id: subject.into(),
        actor_id: actor.into(),
        source,
        activity_type: Some(ty.into()),
        value: Some("John 3:16".into()),
        occurred_on: Some(date!(2026 - 10 - 01)),
        recorded_at: datetime!(2026-10-01 12:00 UTC),
        requires_confirmation: ty == "verse",
        note: None,
        request_key: None,
    }
}

#[test]
fn super_admin_can_verify_cgl_and_view_zone_but_never_giving() {
    let cat = seed();
    let huiting = Actor {
        person_id: "huiting".into(),
        role: Role::SuperAdmin,
    };
    let scope = Scope {
        leads: vec!["grace".into(), "daniel".into(), "hannah".into()],
    };
    let cgl = Actor {
        person_id: "grace".into(),
        role: Role::Cgl,
    };
    let cgl_scope = Scope {
        leads: vec!["daniel".into()],
    };
    let member = Actor {
        person_id: "daniel".into(),
        role: Role::Member,
    };

    assert!(can_manage_zone(&huiting));
    assert!(!can_manage_zone(&cgl));
    assert!(!can_manage_zone(&member));

    assert!(can_manage_cg_members(&huiting, false));
    assert!(can_manage_cg_members(&cgl, true));
    assert!(!can_manage_cg_members(&cgl, false));
    assert!(!can_manage_cg_members(&member, false));

    let grace_waiting = replay(&[submitted("g1", "grace", "grace", Source::Member, "verse")])[0].clone();
    assert_eq!(grace_waiting.state, ItemState::Pending);

    // Huiting can view Grace, log, confirm, chat; cannot view Giving.
    assert!(can(&huiting, &scope, Action::ViewJourney, "grace", None, &cat));
    assert!(can(
        &huiting,
        &scope,
        Action::Confirm,
        "grace",
        Some(&grace_waiting),
        &cat
    ));
    assert!(can(&huiting, &scope, Action::Chat, "grace", Some(&grace_waiting), &cat));
    assert!(!can(&huiting, &scope, Action::ViewGiving, "daniel", None, &cat));
    assert!(can(&huiting, &scope, Action::ViewGiving, "huiting", None, &cat));

    // Grace cannot confirm her own waiting verse or view Hannah in another CG.
    assert!(!can(
        &cgl,
        &cgl_scope,
        Action::Confirm,
        "grace",
        Some(&grace_waiting),
        &cat
    ));
    assert!(!can(&cgl, &cgl_scope, Action::ViewJourney, "hannah", None, &cat));

    // Confirm-subject rules.
    assert!(can_confirm_subject(&huiting, Role::Cgl, true));
    assert!(can_confirm_subject(&cgl, Role::Member, true));
    assert!(!can_confirm_subject(&cgl, Role::Cgl, true));
    assert!(!can_confirm_subject(&member, Role::Member, true));
}
