//! Who may do what. The whole permission matrix lives in `can`.

use crate::catalogue::Catalogue;
use crate::events::{Item, ItemState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Member,
    Cgl,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Actor {
    pub person_id: String,
    pub role: Role,
}

/// Worked out per request from current CG memberships; never stored on items.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scope {
    /// Members of the CGs the actor leads today.
    pub leads: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    ViewJourney,
    ViewGiving,
    Log,
    Withdraw,
    Void,
    Confirm,
    Chat,
}

/// Whether `actor` may do `action` on `subject_id`'s journey (and `item`, for item actions).
pub fn can(
    actor: &Actor,
    scope: &Scope,
    action: Action,
    subject_id: &str,
    item: Option<&Item>,
    catalogue: &Catalogue,
) -> bool {
    let own = actor.person_id == subject_id;
    // CGL powers need both the role and a current lead of this member.
    let leads = !own && actor.role == Role::Cgl && scope.leads.iter().any(|m| m == subject_id);
    if !own && !leads {
        return false;
    }
    let on_item = |pred: &dyn Fn(&Item) -> bool| item.is_some_and(|i| i.subject_id == subject_id && pred(i));
    let entered_it = |i: &Item| i.entered_by == actor.person_id;
    match action {
        Action::ViewJourney | Action::Log => true,
        Action::ViewGiving => own || catalogue.giving_visible_to_cgl,
        Action::Withdraw => own && on_item(&|i| entered_it(i) && i.state.is_waiting()),
        Action::Void => on_item(&|i| i.state == ItemState::Counts && (leads || entered_it(i))),
        Action::Confirm | Action::Chat => leads && on_item(&|i| i.state.is_waiting()),
    }
}
