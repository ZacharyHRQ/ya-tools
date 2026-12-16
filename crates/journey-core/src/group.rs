//! The CGL's picture of their CG, one area at a time (design 008).
//! Areas are laid out side by side within the CG; members are never ranked.

use time::Date;

use crate::catalogue::{Area, Catalogue, Display, STAGES};
use crate::events::Item;
use crate::journey::{AreaView, Basis, area_view};

/// One member of the CG: id and the day they joined (used for trend snapshots).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupMember {
    pub id: String,
    pub joined: Date,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GroupArea {
    /// `by_stage[s]` lists member ids at stage `s` (0 = first step ahead), in the
    /// order the members were given. `defined` = how many stages have a rule.
    Stages {
        by_stage: [Vec<String>; STAGES + 1],
        mean: f64,
        defined: usize,
    },
    /// e.g. Membership: who has / hasn't logged it yet.
    YesNo {
        yes_label: String,
        yes: Vec<String>,
        no: Vec<String>,
    },
    /// A number per member, if a category uses `Display::Count`.
    Numbers {
        label: String,
        values: Vec<(String, usize)>,
    },
}

/// The CG's spread in one category, on `basis`. `items` may hold every member's
/// items; each member's own are picked out by `subject_id`. `None` for an unknown
/// category or an empty CG.
pub fn group_area(
    catalogue: &Catalogue,
    area_id: &str,
    members: &[GroupMember],
    items: &[Item],
    basis: Basis,
) -> Option<GroupArea> {
    let area = catalogue.area(area_id)?;
    if members.is_empty() {
        return None;
    }
    let views: Vec<(String, AreaView)> = members
        .iter()
        .map(|m| {
            let own: Vec<Item> = items.iter().filter(|i| i.subject_id == m.id).cloned().collect();
            area_view(catalogue, area_id, &own, basis).map(|v| (m.id.clone(), v))
        })
        .collect::<Option<_>>()?;
    Some(match &area.display {
        Display::Stages => {
            let mut by_stage: [Vec<String>; STAGES + 1] = Default::default();
            let mut total = 0usize;
            for (id, view) in views {
                if let AreaView::Stages { stage, .. } = view {
                    total += stage as usize;
                    by_stage[(stage as usize).min(STAGES)].push(id);
                }
            }
            GroupArea::Stages {
                by_stage,
                mean: total as f64 / members.len() as f64,
                defined: area.stages.iter().take_while(|s| s.rule.is_some()).count(),
            }
        }
        Display::YesNo { yes: yes_label, .. } => {
            let (mut yes, mut no) = (Vec::new(), Vec::new());
            for (id, view) in views {
                match view {
                    AreaView::YesNo { yes: true, .. } => yes.push(id),
                    _ => no.push(id),
                }
            }
            GroupArea::YesNo {
                yes_label: yes_label.clone(),
                yes,
                no,
            }
        }
        Display::Count { label, .. } => GroupArea::Numbers {
            label: label.clone(),
            values: views
                .into_iter()
                .map(|(id, v)| (id, if let AreaView::Count { n, .. } = v { n } else { 0 }))
                .collect(),
        },
    })
}

/// Design 007: one overall stage per member, the lowest stage reached across
/// the staged categories ("growth is holistic"). Member-only categories (like
/// Giving) are excluded so member and CGL overall stages always match without
/// exposing private data, and so are areas with `in_overall = false` (Membership).
/// An area where the member has reached every stage defined so far doesn't hold
/// them back. Pass views on `Basis::Carried` (domain §6). `None` if there are no
/// staged areas.
pub fn overall_stage(catalogue: &Catalogue, views: &[(String, AreaView)]) -> Option<u8> {
    views
        .iter()
        .filter_map(|(area_id, view)| {
            let area = catalogue.area(area_id)?;
            if catalogue.is_member_only(area) || !area.in_overall {
                return None;
            }
            effective_stage(area, view)
        })
        .min()
}

/// The stage a category counts as: having reached every stage defined so far
/// counts as the last one. `None` for categories without stages.
pub fn effective_stage(area: &Area, view: &AreaView) -> Option<u8> {
    let AreaView::Stages { stage, .. } = view else {
        return None;
    };
    let defined = area.stages.iter().take_while(|s| s.rule.is_some()).count();
    Some(if *stage as usize >= defined {
        STAGES as u8
    } else {
        *stage
    })
}

/// Design 020: where a member is on the journey map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageProgress {
    /// The stage they are working through ("You're here"): one above the
    /// overall stage, or the last stage once reached (domain §5).
    pub walking: u8,
    /// Categories that have reached `walking`, of those that decide the overall
    /// stage (never Giving or Membership).
    pub reached: usize,
    pub total: usize,
}

/// Pass views on `Basis::Carried`, like `overall_stage`. `None` if there are no
/// staged areas.
pub fn stage_progress(catalogue: &Catalogue, carried: &[(String, AreaView)]) -> Option<StageProgress> {
    let walking = (overall_stage(catalogue, carried)? + 1).min(STAGES as u8);
    let stages: Vec<u8> = carried
        .iter()
        .filter_map(|(area_id, view)| {
            let area = catalogue.area(area_id)?;
            if catalogue.is_member_only(area) || !area.in_overall {
                return None;
            }
            effective_stage(area, view)
        })
        .collect();
    Some(StageProgress {
        walking,
        reached: stages.iter().filter(|s| **s >= walking).count(),
        total: stages.len(),
    })
}

/// Smallest CG for which members see a shared focus: below this, a line about
/// "the CG" could point to one person.
pub const FOCUS_MIN_MEMBERS: usize = 4;

/// Design 007: the areas a CG is "growing together in" and has "room to grow
/// together in", as area ids. Up to two each, never overlapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CgFocus {
    pub growing: Vec<String>,
    pub room: Vec<String>,
}

/// Picks the shared focus from each staged area's spread. Areas are compared by
/// the share of their defined stages the CG has reached on average, so an area
/// with fewer defined stages isn't always "room to grow". Ties keep catalogue
/// order. Areas with `in_overall = false` are left out. Pass groups on
/// `Basis::Carried`. `None` for a CG smaller than `FOCUS_MIN_MEMBERS`, or when
/// every area is level (nothing to say).
pub fn cg_focus(catalogue: &Catalogue, groups: &[(String, GroupArea)], members: usize) -> Option<CgFocus> {
    if members < FOCUS_MIN_MEMBERS {
        return None;
    }
    let mut shares: Vec<(usize, &str, f64)> = groups
        .iter()
        .enumerate()
        .filter(|(_, (id, _))| catalogue.area(id).is_some_and(|a| a.in_overall))
        .filter_map(|(i, (id, g))| match g {
            GroupArea::Stages { mean, defined, .. } if *defined > 0 => Some((i, id.as_str(), mean / *defined as f64)),
            _ => None,
        })
        .collect();
    let (lo, hi) = shares
        .iter()
        .fold((f64::MAX, f64::MIN), |(lo, hi), s| (lo.min(s.2), hi.max(s.2)));
    if shares.is_empty() || hi - lo < 1e-9 {
        return None;
    }
    shares.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    let growing: Vec<String> = shares
        .iter()
        .filter(|s| s.2 > lo)
        .take(2)
        .map(|s| s.1.to_string())
        .collect();
    shares.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
    let room = shares
        .iter()
        .filter(|s| s.2 < hi && !growing.iter().any(|g| g == s.1))
        .take(2)
        .map(|s| s.1.to_string())
        .collect();
    Some(CgFocus { growing, room })
}
