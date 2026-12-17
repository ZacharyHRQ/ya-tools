//! What a member sees for each category, worked out from counted items: all-time,
//! or within one calendar year for per-year areas (domain §6).

use std::collections::HashSet;
use std::fmt;

use time::OffsetDateTime;

use crate::catalogue::{Area, Catalogue, Display, Rule, Window, normalise};
use crate::events::{Event, EventKind, Item, ItemState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AreaView {
    Stages {
        /// 0 = not started; 1–4 = stage reached.
        stage: u8,
        /// `None` once every stage is reached.
        next_step: Option<String>,
        /// e.g. "2 gospels · 3 verses · 0 other books".
        progress: String,
        /// The next stage has no rule yet.
        being_defined: bool,
        /// The calendar year counted, for per-year areas; `None` for all-time.
        year: Option<i32>,
    },
    Count {
        label: String,
        n: usize,
    },
    YesNo {
        yes: bool,
        label: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    pub year: i32,
    pub month: u8,
}

impl YearMonth {
    /// Parses "YYYY-MM".
    pub fn parse(text: &str) -> Option<YearMonth> {
        let (year, month) = text.trim().split_once('-')?;
        if year.len() != 4 || month.len() != 2 {
            return None;
        }
        let year = year.parse().ok()?;
        let month: u8 = month.parse().ok()?;
        (1..=12).contains(&month).then_some(YearMonth { year, month })
    }
}

impl fmt::Display for YearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

/// Which year per-year areas are looked at in (domain §6). All-time areas
/// ignore it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    /// Entries dated in this calendar year only: what an area card shows.
    Year(i32),
    /// The higher stage of this year and the year before: what summaries use
    /// (overall stage, CG focus, CG trend), so 1 January never lowers them.
    Carried(i32),
}

/// The view of one category from counted items (`ItemState::Counts`), on `basis`.
/// `items` must belong to that member.
pub fn area_view(catalogue: &Catalogue, area_id: &str, items: &[Item], basis: Basis) -> Option<AreaView> {
    let area = catalogue.area(area_id)?;
    match (area.window, basis) {
        (None, _) => Some(view_of(catalogue, area, &Counting::new(catalogue, items, None))),
        (Some(Window::Year), Basis::Year(y)) => {
            Some(view_of(catalogue, area, &Counting::new(catalogue, items, Some(y))))
        }
        (Some(Window::Year), Basis::Carried(y)) => {
            let this = view_of(catalogue, area, &Counting::new(catalogue, items, Some(y)));
            let last = view_of(catalogue, area, &Counting::new(catalogue, items, Some(y - 1)));
            Some(if stage_of(&last) > stage_of(&this) { last } else { this })
        }
    }
}

/// The first activity still missing for `area_id` to reach `stage`, so a Log
/// link opens the right form. Entries waiting for a leader aren't asked for
/// again. `None` if there is nothing left to log.
pub fn missing_activity<'a>(
    catalogue: &'a Catalogue,
    area_id: &str,
    stage: u8,
    items: &[Item],
    basis: Basis,
) -> Option<&'a str> {
    let area = catalogue.area(area_id)?;
    let year = match (area.window, basis) {
        (Some(Window::Year), Basis::Year(y) | Basis::Carried(y)) => Some(y),
        (None, _) => None,
    };
    let logged: Vec<Item> = items
        .iter()
        .cloned()
        .map(|mut i| {
            if i.state.is_waiting() {
                i.state = ItemState::Counts;
            }
            i
        })
        .collect();
    let counting = Counting::new(catalogue, &logged, year);
    area.stages
        .iter()
        .take(stage as usize)
        .filter_map(|s| s.rule.as_ref())
        .find_map(|r| counting.missing(r))
}

/// Years in which the member has counted entries in this area, newest first.
pub fn active_years(catalogue: &Catalogue, area_id: &str, items: &[Item]) -> Vec<i32> {
    let mut years: Vec<i32> = items
        .iter()
        .filter(|i| i.state == ItemState::Counts && catalogue.area_of(&i.activity_type) == Some(area_id))
        .map(|i| i.occurred_on.year())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    years.sort_unstable_by(|a, b| b.cmp(a));
    years
}

fn stage_of(view: &AreaView) -> u8 {
    match view {
        AreaView::Stages { stage, .. } => *stage,
        AreaView::YesNo { yes, .. } => u8::from(*yes),
        AreaView::Count { n, .. } => u8::from(*n > 0),
    }
}

fn view_of(catalogue: &Catalogue, area: &Area, counting: &Counting) -> AreaView {
    match &area.display {
        Display::Stages => stages_view(catalogue, area, counting),
        Display::Count { activity_type, label } => AreaView::Count {
            label: label.clone(),
            n: counting.count(activity_type),
        },
        Display::YesNo { activity_type, yes, no } => {
            let done = counting.has(activity_type, None);
            AreaView::YesNo {
                yes: done,
                label: if done { yes.clone() } else { no.clone() },
            }
        }
    }
}

/// When anything was last logged for this member (by them or by their CGL).
pub fn last_updated(events: &[Event], subject_id: &str) -> Option<OffsetDateTime> {
    events
        .iter()
        .filter(|e| e.kind == EventKind::Submitted && e.subject_id == subject_id)
        .map(|e| e.recorded_at)
        .max()
}

fn stages_view(catalogue: &Catalogue, area: &Area, counting: &Counting) -> AreaView {
    let reached = area
        .stages
        .iter()
        .take_while(|s| s.rule.as_ref().is_some_and(|r| counting.meets(r)))
        .count();
    let next = area.stages.get(reached);
    AreaView::Stages {
        stage: reached as u8,
        next_step: next.map(|s| s.next_step.clone()),
        progress: progress_text(catalogue, area, counting),
        being_defined: next.is_some_and(|s| s.rule.is_none()),
        year: counting.year,
    }
}

/// e.g. "2 gospels · 3 verses · 0 other books" or "Served in: CG, Zone".
fn progress_text(catalogue: &Catalogue, area: &Area, counting: &Counting) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for rule in area.stages.iter().filter_map(|s| s.rule.as_ref()) {
        rule.visit(&mut |r| {
            let (activity_type, part) = match r {
                Rule::Count { activity_type, .. } | Rule::Average { activity_type, .. } => {
                    (activity_type, PartKind::Count)
                }
                Rule::Distinct { activity_type, .. } => (activity_type, PartKind::Distinct),
                Rule::Has {
                    activity_type,
                    value: Some(_),
                } => (activity_type, PartKind::Values),
                _ => return,
            };
            if seen.contains(&activity_type.as_str()) {
                return;
            }
            seen.push(activity_type);
            let t = catalogue.activity_type(activity_type);
            let label = t.and_then(|t| t.progress_label.as_deref()).unwrap_or(activity_type);
            // "1 gospel", not "1 gospels".
            let counted = |n: usize| match t.and_then(|t| t.progress_label_one.as_deref()) {
                Some(one) if n == 1 => format!("1 {one}"),
                _ => format!("{n} {label}"),
            };
            parts.push(match part {
                PartKind::Count => counted(counting.count(activity_type)),
                PartKind::Distinct => counted(counting.distinct(activity_type)),
                PartKind::Values => {
                    let values = counting.values(activity_type);
                    format!(
                        "{label}: {}",
                        if values.is_empty() {
                            "none yet".into()
                        } else {
                            values.join(", ")
                        }
                    )
                }
            });
        });
    }
    parts.join(" · ")
}

enum PartKind {
    Count,
    Distinct,
    Values,
}

/// The member's counted items (all-time, or in one year), with the questions rules ask of them.
struct Counting<'a> {
    catalogue: &'a Catalogue,
    items: Vec<&'a Item>,
    year: Option<i32>,
}

impl<'a> Counting<'a> {
    fn new(catalogue: &'a Catalogue, items: &'a [Item], year: Option<i32>) -> Self {
        Counting {
            catalogue,
            items: items
                .iter()
                .filter(|i| i.state == ItemState::Counts && year.is_none_or(|y| i.occurred_on.year() == y))
                .collect(),
            year,
        }
    }

    /// Mean score of the entries that have one; `None` if none do.
    fn average(&self, activity_type: &str) -> Option<f64> {
        let scores: Vec<f64> = self
            .items
            .iter()
            .filter(|i| i.activity_type == activity_type)
            .filter_map(|i| self.catalogue.score(activity_type, i.value.as_deref()?))
            .collect();
        (!scores.is_empty()).then(|| scores.iter().sum::<f64>() / scores.len() as f64)
    }

    fn count(&self, activity_type: &str) -> usize {
        self.items.iter().filter(|i| i.activity_type == activity_type).count()
    }

    fn distinct(&self, activity_type: &str) -> usize {
        self.items
            .iter()
            .filter(|i| i.activity_type == activity_type)
            .filter_map(|i| i.value.as_deref().map(normalise))
            .collect::<HashSet<_>>()
            .len()
    }

    fn has(&self, activity_type: &str, value: Option<&str>) -> bool {
        self.items.iter().any(|i| {
            i.activity_type == activity_type
                && value.is_none_or(|v| i.value.as_deref().is_some_and(|iv| normalise(iv) == normalise(v)))
        })
    }

    /// Distinct values in the order first logged, as originally written.
    fn values(&self, activity_type: &str) -> Vec<String> {
        let mut seen = HashSet::new();
        self.items
            .iter()
            .filter(|i| i.activity_type == activity_type)
            .filter_map(|i| i.value.clone())
            .filter(|v| seen.insert(normalise(v)))
            .collect()
    }

    /// The activity type of the first unmet part of `rule`.
    fn missing<'r>(&self, rule: &'r Rule) -> Option<&'r str> {
        if self.meets(rule) {
            return None;
        }
        match rule {
            Rule::Always => None,
            Rule::Average { activity_type, .. }
            | Rule::Count { activity_type, .. }
            | Rule::Distinct { activity_type, .. }
            | Rule::Has { activity_type, .. } => Some(activity_type),
            Rule::AllOf(rules) | Rule::OneOf(rules) => rules.iter().find_map(|r| self.missing(r)),
        }
    }

    fn meets(&self, rule: &Rule) -> bool {
        match rule {
            Rule::Always => true,
            Rule::Average {
                activity_type,
                at_least,
            } => self.average(activity_type).is_some_and(|a| a >= *at_least),
            Rule::Count { activity_type, n } => self.count(activity_type) >= *n,
            Rule::Distinct { activity_type, n } => self.distinct(activity_type) >= *n,
            Rule::Has { activity_type, value } => self.has(activity_type, value.as_deref()),
            Rule::AllOf(rules) => rules.iter().all(|r| self.meets(r)),
            Rule::OneOf(rules) => rules.iter().any(|r| self.meets(r)),
        }
    }
}
