//! Pastoral personal engagement (private weekly rhythm, derived milestone badges,
//! recent stage-ups, daily verse practice, active growth areas) and non-competitive
//! 30-day group engagement rates for CGLs and the Zone Leader.

use std::collections::HashSet;

use time::{Date, Duration, OffsetDateTime};

use crate::catalogue::{Catalogue, QuizVerse};
use crate::events::{Event, EventKind, Item, ItemState, replay};
use crate::journey::{AreaView, Basis, area_view};

/// A member's private weekly rhythm, 100% derived from non-withdrawn, non-voided items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonalRhythm {
    pub current_weeks: usize,
    pub best_weeks: usize,
    pub active_this_week: bool,
    pub recent_30d_entries: usize,
    /// `[week-3, week-2, week-1, this_week]` (oldest to newest, Monday–Sunday).
    pub last_4_weeks: [bool; 4],
}

/// Maps a calendar date to a consecutive Monday-based week index.
/// In Julian Day Numbers, `0` is Monday (1 Jan 4713 BC), so `jdn.div_euclid(7)`
/// increments every Monday!
fn week_index(d: Date) -> i32 {
    d.to_julian_day().div_euclid(7)
}

/// Computes a member's private weekly rhythm from their own items.
pub fn personal_rhythm(items: &[Item], today: Date) -> PersonalRhythm {
    let active_items: Vec<&Item> = items
        .iter()
        .filter(|i| !matches!(i.state, ItemState::Withdrawn | ItemState::Voided))
        .collect();

    let cutoff_30d = today - Duration::days(30);
    let recent_30d_entries = active_items
        .iter()
        .filter(|i| i.occurred_on >= cutoff_30d && i.occurred_on <= today)
        .count();

    let this_week = week_index(today);
    let weeks: HashSet<i32> = active_items
        .iter()
        .filter(|i| i.occurred_on <= today)
        .map(|i| week_index(i.occurred_on))
        .collect();

    let active_this_week = weeks.contains(&this_week);
    let last_4_weeks = [
        weeks.contains(&(this_week - 3)),
        weeks.contains(&(this_week - 2)),
        weeks.contains(&(this_week - 1)),
        active_this_week,
    ];

    // Monday grace: if this week hasn't started yet, count consecutive weeks ending last week.
    let mut current_weeks = 0usize;
    let mut cursor = if active_this_week {
        Some(this_week)
    } else if weeks.contains(&(this_week - 1)) {
        Some(this_week - 1)
    } else {
        None
    };
    while let Some(w) = cursor {
        if weeks.contains(&w) {
            current_weeks += 1;
            cursor = Some(w - 1);
        } else {
            break;
        }
    }

    let mut sorted: Vec<i32> = weeks.into_iter().collect();
    sorted.sort_unstable();
    let mut best_weeks = 0usize;
    let mut run = 0usize;
    let mut prev: Option<i32> = None;
    for w in sorted {
        if prev.is_some_and(|p| p + 1 == w) {
            run += 1;
        } else {
            run = 1;
        }
        best_weeks = best_weeks.max(run);
        prev = Some(w);
    }

    PersonalRhythm {
        current_weeks,
        best_weeks,
        active_this_week,
        recent_30d_entries,
        last_4_weeks,
    }
}

/// A private personal milestone badge derived from the member's own log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MilestoneBadge {
    pub id: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub earned: bool,
}

/// Derives the 8 personal milestone badges for a member (never shown to others).
pub fn milestone_badges(
    cat: &Catalogue,
    items: &[Item],
    views: &[(String, AreaView)],
    overall: Option<u8>,
    rhythm: &PersonalRhythm,
    shared_reflections: usize,
    done_goals: usize,
) -> Vec<MilestoneBadge> {
    let counted: Vec<&Item> = items.iter().filter(|i| i.state == ItemState::Counts).collect();
    let stage_for = |area_id: &str| -> u8 {
        views
            .iter()
            .find(|(id, _)| id == area_id)
            .and_then(|(_, v)| match v {
                AreaView::Stages { stage, .. } => Some(*stage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let count_area = |area_id: &str| -> usize {
        counted
            .iter()
            .filter(|i| cat.area_of(&i.activity_type) == Some(area_id))
            .count()
    };

    vec![
        MilestoneBadge {
            id: "first_step",
            title: "First step",
            detail: "Logged your first counted entry",
            earned: !counted.is_empty(),
        },
        MilestoneBadge {
            id: "steady_rhythm",
            title: "Steady rhythm",
            detail: "Active for 3 consecutive weeks",
            earned: rhythm.best_weeks >= 3,
        },
        MilestoneBadge {
            id: "word_rooted",
            title: "Rooted in Word",
            detail: "Reached Stage 1 in Growing in Word",
            earned: stage_for("word") >= 1,
        },
        MilestoneBadge {
            id: "faithful_prayer",
            title: "Faithful in prayer",
            detail: "Attended 3 or more PnPs this year",
            earned: stage_for("prayer") >= 2,
        },
        MilestoneBadge {
            id: "servant_heart",
            title: "Servant heart",
            detail: "Served or volunteered in Good Works or Serving",
            earned: count_area("serving") > 0 || count_area("goodworks") > 0,
        },
        MilestoneBadge {
            id: "encourager",
            title: "CG encourager",
            detail: "Shared a reflection with your CG",
            earned: shared_reflections > 0,
        },
        MilestoneBadge {
            id: "goal_keeper",
            title: "Goal finisher",
            detail: "Completed a personal goal",
            earned: done_goals > 0,
        },
        MilestoneBadge {
            id: "holistic_stage",
            title: "Holistic foundation",
            detail: "Reached Stage 1 overall across shared categories",
            earned: overall.is_some_and(|s| s >= 1),
        },
    ]
}

/// A category where the member moved up a stage in the last 7 days.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageUp {
    pub area_id: String,
    pub area_name: String,
    pub stage: u8,
}

/// Returns categories whose stage on `today` is higher than 7 days before `now`.
pub fn recent_stage_ups(
    cat: &Catalogue,
    events: &[Event],
    today: Date,
    now: OffsetDateTime,
    include_member_only: bool,
) -> Vec<StageUp> {
    let cutoff = now - Duration::days(7);
    let current_items = replay(events);
    let prev_events: Vec<Event> = events.iter().filter(|e| e.recorded_at < cutoff).cloned().collect();
    let prev_items = replay(&prev_events);
    let basis = Basis::Year(today.year());

    let stage_of = |items: &[Item], area_id: &str| -> u8 {
        match area_view(cat, area_id, items, basis) {
            Some(AreaView::Stages { stage, .. }) => stage,
            _ => 0,
        }
    };

    let mut ups = Vec::new();
    for area in &cat.areas {
        if (!include_member_only && cat.is_member_only(area)) || !area.in_overall {
            continue;
        }
        let now_stage = stage_of(&current_items, &area.id);
        let prev_stage = stage_of(&prev_items, &area.id);
        if now_stage > prev_stage {
            ups.push(StageUp {
                area_id: area.id.clone(),
                area_name: area.name.clone(),
                stage: now_stage,
            });
        }
    }
    ups
}

/// Deterministic daily verse from `cat.quiz_verses` for `today`.
pub fn daily_verse(cat: &Catalogue, today: Date) -> Option<&QuizVerse> {
    if cat.quiz_verses.is_empty() {
        return None;
    }
    let key = (today.year().unsigned_abs() as usize)
        .saturating_mul(366)
        .saturating_add(today.ordinal() as usize);
    Some(&cat.quiz_verses[key % cat.quiz_verses.len()])
}

/// An active category to highlight in "Where you're growing" (draft 018).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrowingArea {
    pub area_id: String,
    pub name: String,
    pub stage: u8,
    pub next_step: Option<String>,
    pub primary_log_type: Option<String>,
}

/// Picks up to 3 active areas (`stage >= 1`, excluding Membership's free Stage 1),
/// sorted by highest stage then catalogue order, each paired with its primary activity type.
pub fn where_growing(cat: &Catalogue, views: &[(String, AreaView)], include_member_only: bool) -> Vec<GrowingArea> {
    let mut ranked: Vec<(usize, u8, GrowingArea)> = Vec::new();
    for (idx, (area_id, view)) in views.iter().enumerate() {
        let Some(area) = cat.area(area_id) else {
            continue;
        };
        if !include_member_only && cat.is_member_only(area) {
            continue;
        }
        let AreaView::Stages { stage, next_step, .. } = view else {
            continue;
        };
        // Membership starts at Stage 1 with no requirement; only show it once baptised (Stage 2+).
        let meaningful = if area.in_overall { *stage >= 1 } else { *stage >= 2 };
        if !meaningful {
            continue;
        }
        let primary_log_type = cat
            .activity_types
            .iter()
            .find(|t| t.area == area.id && !t.retired)
            .map(|t| t.id.clone());
        ranked.push((
            idx,
            *stage,
            GrowingArea {
                area_id: area.id.clone(),
                name: area.name.clone(),
                stage: *stage,
                next_step: next_step.clone(),
                primary_log_type,
            },
        ));
    }
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked.into_iter().take(3).map(|(_, _, g)| g).collect()
}

/// Non-competitive engagement summary for a CG or the YA zone (CGL / Zone Leader only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupEngagement {
    pub total_members: usize,
    pub active_30d: usize,
    pub active_7d: usize,
    pub rate_30d_pct: u8,
    pub entries_30d: usize,
    /// Ids from `member_ids` (in input order) with no submission in the last 30 days.
    pub quiet_member_ids: Vec<String>,
}

/// Computes trailing 30-day and 7-day engagement from `EventKind::Submitted` events.
pub fn group_engagement(member_ids: &[&str], events: &[Event], now: OffsetDateTime) -> GroupEngagement {
    let cutoff_30d = now - Duration::days(30);
    let cutoff_7d = now - Duration::days(7);

    let mut active_30d_set: HashSet<&str> = HashSet::new();
    let mut active_7d_set: HashSet<&str> = HashSet::new();
    let mut entries_30d = 0usize;

    for e in events {
        if e.kind != EventKind::Submitted {
            continue;
        }
        if !member_ids.contains(&e.subject_id.as_str()) {
            continue;
        }
        if e.recorded_at >= cutoff_30d && e.recorded_at <= now {
            entries_30d += 1;
            active_30d_set.insert(e.subject_id.as_str());
        }
        if e.recorded_at >= cutoff_7d && e.recorded_at <= now {
            active_7d_set.insert(e.subject_id.as_str());
        }
    }

    let total_members = member_ids.len();
    let active_30d = active_30d_set.len();
    let active_7d = active_7d_set.len();
    let rate_30d_pct = if total_members == 0 {
        0
    } else {
        ((active_30d as f64 / total_members as f64) * 100.0).round() as u8
    };
    let quiet_member_ids = member_ids
        .iter()
        .filter(|id| !active_30d_set.contains(*id))
        .map(|id| (*id).to_string())
        .collect();

    GroupEngagement {
        total_members,
        active_30d,
        active_7d,
        rate_30d_pct,
        entries_30d,
        quiet_member_ids,
    }
}
