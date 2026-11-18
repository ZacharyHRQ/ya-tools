//! Pure business rules for the discipleship journey (design 004).
//!
//! No database, web or Worker code lives here, so everything is tested with
//! plain `cargo test`. The Worker crate loads events from D1, calls these
//! functions, and renders the result.

mod access;
mod catalogue;
mod events;
mod goals;
mod group;
mod journey;
mod trend;

pub use access::{Action, Actor, Role, Scope, can};
pub use catalogue::{ActivityType, Area, Catalogue, CatalogueError, Cycle, Display, Field, Rule, STAGES, Stage};
pub use events::{
    Event, EventKind, Item, ItemState, NotAllowed, Note, Source, confirm_all_candidates, next_state, replay,
};
pub use goals::{Goal, GoalEvent, GoalEventKind, GoalState, Horizon, replay_goals};
pub use group::{CgFocus, FOCUS_MIN_MEMBERS, GroupArea, GroupMember, cg_focus, group_area, overall_stage};
pub use journey::{AreaView, YearMonth, area_view, area_view_for, giving_months, last_updated, pro_rated};
pub use trend::{TrendMonth, cg_trend, moved_up};

/// The seed catalogue shipped with the app (`catalogue/catalogue.toml`).
pub const SEED_CATALOGUE: &str = include_str!("../../../catalogue/catalogue.toml");
