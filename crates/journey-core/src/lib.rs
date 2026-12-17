//! Pure business rules for the discipleship journey (design 004).
//!
//! No database, web or Worker code lives here, so everything is tested with
//! plain `cargo test`. The Worker crate loads events from D1, calls these
//! functions, and renders the result.

mod access;
mod auth;
mod catalogue;
mod engagement;
mod events;
mod goals;
mod group;
mod insights;
mod journey;
mod trend;

pub use access::{Action, Actor, Role, Scope, can, can_confirm_subject, can_manage_cg_members, can_manage_zone};
pub use auth::{
    MAGIC_LINK_TTL_SECS, MAX_LINKS_PER_EMAIL_15M, MAX_LINKS_PER_IP_15M, SESSION_TTL_SECS, magic_link_email_bodies,
    normalise_email, sha256_hex,
};
pub use catalogue::{
    ActivityType, Area, Catalogue, CatalogueError, Display, Field, Library, LibraryVerse, QuizVerse, Rule, STAGES,
    Stage, StageInfo, Window,
};
pub use engagement::{
    GroupEngagement, GrowingArea, MilestoneBadge, PersonalRhythm, StageUp, daily_verse, group_engagement,
    milestone_badges, personal_rhythm, recent_stage_ups, where_growing,
};
pub use events::{
    Event, EventKind, Item, ItemState, NotAllowed, Note, Source, confirm_all_candidates, next_state, replay,
};
pub use goals::{Goal, GoalEvent, GoalEventKind, GoalState, Horizon, replay_goals};
pub use group::{
    CgFocus, FOCUS_MIN_MEMBERS, GroupArea, GroupMember, StageProgress, cg_focus, effective_stage, group_area,
    overall_stage, stage_progress,
};
pub use insights::{CategoryScore, MemberInsights, SNAPSHOT_MIN_STARTED, member_insights, started_shared_areas};
pub use journey::{AreaView, Basis, YearMonth, active_years, area_view, last_updated, missing_activity};
pub use trend::{TrendMonth, cg_trend, moved_up};

/// The seed catalogue shipped with the app (`catalogue/catalogue.toml`).
pub const SEED_CATALOGUE: &str = include_str!("../../../catalogue/catalogue.toml");
