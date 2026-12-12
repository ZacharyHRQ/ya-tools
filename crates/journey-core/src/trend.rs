//! How the CG has moved, month by month (design 013).
//! CGL only, and never per person: every number is about the whole CG.

use time::OffsetDateTime;

use crate::catalogue::Catalogue;
use crate::events::{Event, EventKind, replay};
use crate::group::{GroupArea, GroupMember, group_area};
use crate::journey::{Basis, YearMonth};

/// One month of the CG's trend.
#[derive(Debug, Clone, PartialEq)]
pub struct TrendMonth {
    pub month: YearMonth,
    /// Entries the CG logged in this month (by when they were logged).
    pub logged: usize,
    /// The CG's growth at the month's end: the average, over shared staged
    /// categories, of the share of defined stages reached, from 0 to 1.
    /// `None` if nobody had joined yet.
    pub growth: Option<f64>,
    /// The same share per staged category, in catalogue order.
    pub areas: Vec<(String, f64)>,
}

/// Replays the log as it stood at each cut-off. `months` pairs each month with
/// its cut-off (the month's last moment, or now for the current month), in
/// order. An entry counts from when it was logged or confirmed, never earlier,
/// and a member counts only from the day they joined. Per-year areas use
/// `Basis::Carried` for the cut-off's year, so January is not a cliff.
pub fn cg_trend(
    catalogue: &Catalogue,
    members: &[GroupMember],
    events: &[Event],
    months: &[(YearMonth, OffsetDateTime)],
) -> Vec<TrendMonth> {
    let mut out = Vec::new();
    let mut previous: Option<OffsetDateTime> = None;
    for &(month, cutoff) in months {
        let logged = events
            .iter()
            .filter(|e| e.kind == EventKind::Submitted && e.recorded_at <= cutoff)
            .filter(|e| previous.is_none_or(|p| e.recorded_at > p))
            .count();
        let so_far: Vec<Event> = events.iter().filter(|e| e.recorded_at <= cutoff).cloned().collect();
        let items = replay(&so_far);
        let present: Vec<GroupMember> = members.iter().filter(|m| m.joined <= cutoff.date()).cloned().collect();
        let areas: Vec<(String, f64)> = catalogue
            .areas
            .iter()
            .filter(|a| !catalogue.is_member_only(a) && a.in_overall)
            .filter_map(
                |a| match group_area(catalogue, &a.id, &present, &items, Basis::Carried(cutoff.year()))? {
                    GroupArea::Stages { mean, defined, .. } if defined > 0 => {
                        Some((a.id.clone(), mean / defined as f64))
                    }
                    _ => None,
                },
            )
            .collect();
        let growth = (!areas.is_empty()).then(|| areas.iter().map(|(_, s)| s).sum::<f64>() / areas.len() as f64);
        out.push(TrendMonth {
            month,
            logged,
            growth,
            areas,
        });
        previous = Some(cutoff);
    }
    out
}

/// Staged areas whose share went up between two months, in catalogue order.
pub fn moved_up(before: &TrendMonth, after: &TrendMonth) -> Vec<String> {
    after
        .areas
        .iter()
        .filter(|(id, now)| {
            let then = before.areas.iter().find(|(b, _)| b == id).map_or(0.0, |(_, s)| *s);
            *now > then + 1e-9
        })
        .map(|(id, _)| id.clone())
        .collect()
}
