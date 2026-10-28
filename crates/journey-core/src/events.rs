//! The append-only event log and how items are replayed from it.

use time::{Date, OffsetDateTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Submitted,
    Confirmed,
    ChatRequested,
    Withdrawn,
    Voided,
}

/// Who created an entry. Only `Member` entries ever wait for confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Member,
    Cgl,
    Import,
    Admin,
}

/// One row of the events table. Rows are only ever added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    /// The item this event belongs to; equals `id` for `Submitted`.
    pub item_id: String,
    pub kind: EventKind,
    /// The member whose journey this is.
    pub subject_id: String,
    /// Who did this (the `entered_by` for `Submitted`).
    pub actor_id: String,
    pub source: Source,
    /// `Submitted` only.
    pub activity_type: Option<String>,
    /// `Submitted` only: the detail, e.g. "John", "Romans 12:1", "2026-10".
    pub value: Option<String>,
    /// `Submitted` only: the day the activity happened.
    pub occurred_on: Option<Date>,
    pub recorded_at: OffsetDateTime,
    /// `Submitted` only: copied from the catalogue when logged.
    pub requires_confirmation: bool,
    /// `ChatRequested` and `Voided` only.
    pub note: Option<String>,
    /// Stops a double-tap from logging twice.
    pub request_key: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemState {
    /// Waiting to share with the CGL.
    Pending,
    /// The CGL asked to chat; still pending.
    LetsChat,
    Counts,
    Withdrawn,
    Voided,
}

impl ItemState {
    /// Pending or "let's chat": shown in the CGL's queue.
    pub fn is_waiting(self) -> bool {
        matches!(self, ItemState::Pending | ItemState::LetsChat)
    }
}

/// A note with its author ("Let's chat" note, or a void reason).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub by: String,
    pub text: String,
}

/// An entry as it stands after replaying its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub subject_id: String,
    pub entered_by: String,
    pub source: Source,
    pub activity_type: String,
    pub value: Option<String>,
    pub occurred_on: Date,
    pub recorded_at: OffsetDateTime,
    pub requires_confirmation: bool,
    pub state: ItemState,
    pub confirmed_by: Option<String>,
    pub chat_note: Option<Note>,
    pub voided: Option<Note>,
}

/// A move the state diagram doesn't allow (e.g. confirming a withdrawn item).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAllowed;

/// The state diagram in design 004, Technical Plan §2.
pub fn next_state(state: ItemState, kind: EventKind) -> Result<ItemState, NotAllowed> {
    let _ = (state, kind);
    todo!()
}

/// Replays events (in the order they were recorded) into items, in submission order.
pub fn replay(events: &[Event]) -> Vec<Item> {
    let _ = events;
    todo!()
}
