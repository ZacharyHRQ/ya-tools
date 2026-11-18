//! Member-set goals (design 012). Stored as append-only goal events; a goal's
//! state is replayed from them. Goals never count toward stages.

use time::{Date, OffsetDateTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Horizon {
    /// This month, e.g. "finish a book".
    Month,
    /// This year, e.g. "go on a missions trip".
    Year,
}

impl Horizon {
    /// The period a goal set on `day` belongs to: "2026-11" or "2026".
    pub fn period(self, day: Date) -> String {
        match self {
            Horizon::Month => format!("{:04}-{:02}", day.year(), day.month() as u8),
            Horizon::Year => format!("{:04}", day.year()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalEventKind {
    Set,
    Done,
    /// The member let it go. Never shown as "missed" or "failed".
    LetGo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalEvent {
    pub id: String,
    pub goal_id: String,
    pub member_id: String,
    pub kind: GoalEventKind,
    /// `Set` only.
    pub horizon: Option<Horizon>,
    /// `Set` only: "2026-11" or "2026".
    pub period: Option<String>,
    /// `Set` only.
    pub text: Option<String>,
    /// `Set` only: an optional area the goal belongs to.
    pub area: Option<String>,
    pub recorded_at: OffsetDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalState {
    Open,
    Done,
    LetGo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    pub id: String,
    pub member_id: String,
    pub horizon: Horizon,
    pub period: String,
    pub text: String,
    pub area: Option<String>,
    pub state: GoalState,
    pub set_at: OffsetDateTime,
}

impl Goal {
    /// Whether the goal's month or year includes `today`.
    pub fn is_current(&self, today: Date) -> bool {
        self.period == self.horizon.period(today)
    }
}

/// Replays goal events in recorded order. Only open goals can be marked done or
/// let go, and only by the member who set them; anything else is ignored.
pub fn replay_goals(events: &[GoalEvent]) -> Vec<Goal> {
    let mut goals: Vec<Goal> = Vec::new();
    for e in events {
        match e.kind {
            GoalEventKind::Set => {
                let (Some(horizon), Some(period), Some(text)) = (e.horizon, e.period.clone(), e.text.clone()) else {
                    continue;
                };
                if goals.iter().any(|g| g.id == e.goal_id) {
                    continue;
                }
                goals.push(Goal {
                    id: e.goal_id.clone(),
                    member_id: e.member_id.clone(),
                    horizon,
                    period,
                    text,
                    area: e.area.clone(),
                    state: GoalState::Open,
                    set_at: e.recorded_at,
                });
            }
            GoalEventKind::Done | GoalEventKind::LetGo => {
                if let Some(g) = goals
                    .iter_mut()
                    .find(|g| g.id == e.goal_id && g.member_id == e.member_id && g.state == GoalState::Open)
                {
                    g.state = if e.kind == GoalEventKind::Done {
                        GoalState::Done
                    } else {
                        GoalState::LetGo
                    };
                }
            }
        }
    }
    goals
}
