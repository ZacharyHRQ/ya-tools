//! Who may do what. The whole permission matrix lives in `can`.

use crate::catalogue::Catalogue;
use crate::events::Item;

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
    let _ = (actor, scope, action, subject_id, item, catalogue);
    todo!()
}
