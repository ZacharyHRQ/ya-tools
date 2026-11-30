//! Member goals (design 012).

use journey_core::*;
use time::Duration;
use time::macros::{date, datetime};

fn set(n: i64, goal: &str, who: &str, horizon: Horizon, period: &str, text: &str) -> GoalEvent {
    GoalEvent {
        id: format!("g{n}"),
        goal_id: goal.into(),
        member_id: who.into(),
        kind: GoalEventKind::Set,
        horizon: Some(horizon),
        period: Some(period.into()),
        text: Some(text.into()),
        area: None,
        recorded_at: datetime!(2026-11-01 0:00 UTC) + Duration::minutes(n),
    }
}

fn mark(n: i64, goal: &str, who: &str, kind: GoalEventKind) -> GoalEvent {
    GoalEvent {
        id: format!("g{n}"),
        goal_id: goal.into(),
        member_id: who.into(),
        kind,
        horizon: None,
        period: None,
        text: None,
        area: None,
        recorded_at: datetime!(2026-11-01 0:00 UTC) + Duration::minutes(n),
    }
}

#[test]
fn periods_follow_the_horizon() {
    assert_eq!(Horizon::Month.period(date!(2026 - 11 - 18)), "2026-11");
    assert_eq!(Horizon::Year.period(date!(2026 - 11 - 18)), "2026");
}

#[test]
fn goals_replay_to_open_done_or_let_go() {
    let goals = replay_goals(&[
        set(1, "a", "daniel", Horizon::Month, "2026-11", "Finish Acts"),
        set(2, "b", "daniel", Horizon::Year, "2026", "Go on a missions trip"),
        set(3, "c", "daniel", Horizon::Month, "2026-11", "Invite a friend"),
        mark(4, "a", "daniel", GoalEventKind::Done),
        mark(5, "c", "daniel", GoalEventKind::LetGo),
    ]);
    let state = |id: &str| goals.iter().find(|g| g.id == id).unwrap().state;
    assert_eq!(state("a"), GoalState::Done);
    assert_eq!(state("b"), GoalState::Open);
    assert_eq!(state("c"), GoalState::LetGo);
}

#[test]
fn only_the_member_can_close_their_goal_and_only_once() {
    let goals = replay_goals(&[
        set(1, "a", "daniel", Horizon::Month, "2026-11", "Finish Acts"),
        mark(2, "a", "priya", GoalEventKind::Done),
        mark(3, "a", "daniel", GoalEventKind::LetGo),
        mark(4, "a", "daniel", GoalEventKind::Done),
    ]);
    assert_eq!(goals[0].state, GoalState::LetGo);
}

#[test]
fn current_means_this_month_or_this_year() {
    let goals = replay_goals(&[
        set(1, "a", "daniel", Horizon::Month, "2026-10", "Finish Ruth"),
        set(2, "b", "daniel", Horizon::Year, "2026", "Memorise 8 verses"),
    ]);
    let today = date!(2026 - 11 - 18);
    assert!(!goals[0].is_current(today), "last month's goal is an earlier goal");
    assert!(goals[1].is_current(today));
}
