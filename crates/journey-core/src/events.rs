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
    /// `Submitted`: the member's reflection. `ChatRequested` / `Voided`: the note.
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

/// The items "Confirm all for [member]" confirms: pending ones only. Items the
/// CGL marked "Let's chat" are left for the conversation.
pub fn confirm_all_candidates<'a>(items: &'a [Item], subject_id: &str) -> Vec<&'a Item> {
    items
        .iter()
        .filter(|i| i.subject_id == subject_id && i.state == ItemState::Pending)
        .collect()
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
    /// The member's own reflection, written when logging. Only the member sees it.
    pub reflection: Option<String>,
}

/// A move the state diagram doesn't allow (e.g. confirming a withdrawn item).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAllowed;

/// The state diagram in design 004, Technical Plan §2.
pub fn next_state(state: ItemState, kind: EventKind) -> Result<ItemState, NotAllowed> {
    use EventKind as K;
    use ItemState as S;
    match (state, kind) {
        (S::Pending | S::LetsChat, K::Confirmed) => Ok(S::Counts),
        (S::Pending | S::LetsChat, K::ChatRequested) => Ok(S::LetsChat),
        (S::Pending | S::LetsChat, K::Withdrawn) => Ok(S::Withdrawn),
        (S::Counts, K::Voided) => Ok(S::Voided),
        _ => Err(NotAllowed),
    }
}

/// Replays events (in the order they were recorded) into items, in submission order.
///
/// Writes are checked before they're stored, so a disallowed move shouldn't be in
/// the log. If one is (e.g. a confirm that lost a race with a withdraw), it is
/// ignored and the item keeps its state.
pub fn replay(events: &[Event]) -> Vec<Item> {
    let mut items: Vec<Item> = Vec::new();
    for e in events {
        if e.kind == EventKind::Submitted {
            if let Some(item) = submitted_item(e) {
                items.push(item);
            }
            continue;
        }
        let Some(item) = items.iter_mut().find(|i| i.id == e.item_id) else {
            continue;
        };
        let Ok(state) = next_state(item.state, e.kind) else {
            continue;
        };
        item.state = state;
        let note = || Note {
            by: e.actor_id.clone(),
            text: e.note.clone().unwrap_or_default(),
        };
        match e.kind {
            EventKind::Confirmed => item.confirmed_by = Some(e.actor_id.clone()),
            EventKind::ChatRequested => item.chat_note = Some(note()),
            EventKind::Voided => item.voided = Some(note()),
            EventKind::Submitted | EventKind::Withdrawn => {}
        }
    }
    items
}

/// The item a `Submitted` event creates, or `None` if the event is malformed.
fn submitted_item(e: &Event) -> Option<Item> {
    let waits = e.requires_confirmation && e.source == Source::Member;
    Some(Item {
        id: e.item_id.clone(),
        subject_id: e.subject_id.clone(),
        entered_by: e.actor_id.clone(),
        source: e.source,
        activity_type: e.activity_type.clone()?,
        value: e.value.clone(),
        occurred_on: e.occurred_on?,
        recorded_at: e.recorded_at,
        requires_confirmation: e.requires_confirmation,
        state: if waits { ItemState::Pending } else { ItemState::Counts },
        confirmed_by: None,
        chat_note: None,
        voided: None,
        reflection: e.note.clone(),
    })
}
