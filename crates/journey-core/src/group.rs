//! The CGL's picture of their CG, one area at a time (design 008).
//! Areas are laid out side by side within the CG; members are never ranked.

use time::Date;

use crate::catalogue::{Catalogue, Cycle, Display, STAGES};
use crate::events::Item;
use crate::journey::{AreaView, area_view_for};

/// One member of the CG: id and the day they joined (for pro-rated targets).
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
    /// A number per member, e.g. PnP this cycle or months given.
    Numbers {
        label: String,
        values: Vec<(String, usize)>,
    },
}

/// The CG's spread in one area. `items` may hold every member's items; each
/// member's own are picked out by `subject_id`. `None` for an unknown area or
/// an empty CG.
pub fn group_area(
    catalogue: &Catalogue,
    area_id: &str,
    members: &[GroupMember],
    items: &[Item],
    cycle: &Cycle,
) -> Option<GroupArea> {
    let area = catalogue.area(area_id)?;
    if members.is_empty() {
        return None;
    }
    let views: Vec<(String, AreaView)> = members
        .iter()
        .map(|m| {
            let own: Vec<Item> = items.iter().filter(|i| i.subject_id == m.id).cloned().collect();
            area_view_for(catalogue, area_id, &own, cycle, m.joined).map(|v| (m.id.clone(), v))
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
        Display::Months { .. } => GroupArea::Numbers {
            label: "Months given this cycle".into(),
            values: views
                .into_iter()
                .map(|(id, v)| {
                    (
                        id,
                        if let AreaView::Months { months } = v {
                            months.len()
                        } else {
                            0
                        },
                    )
                })
                .collect(),
        },
    })
}
