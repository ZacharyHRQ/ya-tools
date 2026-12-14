//! Per-member category radar and personal strengths / areas to grow (009).
//! Compares a person's own categories against each other, never members against members.

use crate::catalogue::Catalogue;
use crate::journey::AreaView;

#[derive(Debug, Clone, PartialEq)]
pub struct CategoryScore {
    pub area_id: String,
    pub name: String,
    /// 0.0 to 1.0 across the category's defined stages (or 0.0 / 1.0 for yes/no).
    pub pct: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MemberInsights {
    pub scores: Vec<CategoryScore>,
    /// Up to 2 highest-stage categories (names), empty if all staged categories are level.
    pub strengths: Vec<String>,
    /// Up to 2 lowest-stage categories (names), never overlapping strengths; empty if level.
    pub areas_to_grow: Vec<String>,
}

/// Minimum number of shared staged areas started before radar & personal insights appear (draft 018).
pub const SNAPSHOT_MIN_STARTED: usize = 3;

/// Counts how many shared staged categories (`!member_only && in_overall`) have reached Stage >= 1.
pub fn started_shared_areas(catalogue: &Catalogue, views: &[(String, AreaView)]) -> usize {
    views
        .iter()
        .filter(|(area_id, view)| {
            let Some(area) = catalogue.area(area_id) else {
                return false;
            };
            if catalogue.is_member_only(area) || !area.in_overall {
                return false;
            }
            match view {
                AreaView::Stages { stage, .. } => *stage > 0,
                AreaView::YesNo { yes, .. } => *yes,
                AreaView::Count { n, .. } => *n > 0,
            }
        })
        .count()
}

/// Computes category percentages (for the member's radar) and up to 2 strengths and
/// 2 areas to grow across staged categories. Member-only categories (e.g. Giving) are
/// excluded when `include_member_only` is false. Areas with `in_overall = false`
/// (Membership) stay on the radar but are never a strength or an area to grow.
/// Strengths and areas to grow appear only once `SNAPSHOT_MIN_STARTED` shared categories
/// have started, and member-only categories are never picked in areas to grow.
pub fn member_insights(
    catalogue: &Catalogue,
    views: &[(String, AreaView)],
    include_member_only: bool,
) -> MemberInsights {
    let mut scores = Vec::new();
    let mut staged: Vec<(usize, String, f64, bool)> = Vec::new();

    for (idx, (area_id, view)) in views.iter().enumerate() {
        let Some(area) = catalogue.area(area_id) else {
            continue;
        };
        if !include_member_only && catalogue.is_member_only(area) {
            continue;
        }
        let pct = match view {
            AreaView::Stages { stage, .. } => {
                let defined = area.stages.iter().take_while(|s| s.rule.is_some()).count();
                let pct = if defined == 0 {
                    0.0
                } else {
                    (*stage as f64 / defined as f64).clamp(0.0, 1.0)
                };
                if defined > 0 && area.in_overall {
                    staged.push((idx, area.name.clone(), pct, catalogue.is_member_only(area)));
                }
                pct
            }
            AreaView::YesNo { yes, .. } => {
                if *yes {
                    1.0
                } else {
                    0.0
                }
            }
            AreaView::Count { n, .. } => {
                if *n > 0 {
                    1.0
                } else {
                    0.0
                }
            }
        };
        scores.push(CategoryScore {
            area_id: area.id.clone(),
            name: area.name.clone(),
            pct,
        });
    }

    if started_shared_areas(catalogue, views) < SNAPSHOT_MIN_STARTED {
        return MemberInsights {
            scores,
            strengths: Vec::new(),
            areas_to_grow: Vec::new(),
        };
    }

    let (lo, hi) = staged
        .iter()
        .fold((f64::MAX, f64::MIN), |(lo, hi), s| (lo.min(s.2), hi.max(s.2)));
    if staged.is_empty() || hi - lo < 1e-9 {
        return MemberInsights {
            scores,
            strengths: Vec::new(),
            areas_to_grow: Vec::new(),
        };
    }

    staged.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    let strengths: Vec<String> = staged
        .iter()
        .filter(|s| s.2 > lo)
        .take(2)
        .map(|s| s.1.clone())
        .collect();

    staged.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
    let areas_to_grow: Vec<String> = staged
        .iter()
        .filter(|s| !s.3 && s.2 < hi && !strengths.iter().any(|st| st == &s.1))
        .take(2)
        .map(|s| s.1.clone())
        .collect();

    MemberInsights {
        scores,
        strengths,
        areas_to_grow,
    }
}
