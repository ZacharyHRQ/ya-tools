//! What a member sees for each area, worked out from their items.

use std::collections::{BTreeSet, HashSet};
use std::fmt;

use time::{Date, Month, OffsetDateTime};

use crate::catalogue::{Area, Catalogue, Cycle, Display, Rule};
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
    },
    Count {
        label: String,
        n: usize,
    },
    Months {
        months: BTreeSet<YearMonth>,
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

    fn first_day(self) -> Option<Date> {
        Date::from_calendar_date(self.year, Month::try_from(self.month).ok()?, 1).ok()
    }
}

impl fmt::Display for YearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

/// The view of one area for one member. `items` must belong to that member.
pub fn area_view(catalogue: &Catalogue, area_id: &str, items: &[Item], cycle: &Cycle) -> Option<AreaView> {
    let area = catalogue.area(area_id)?;
    let counting = Counting::new(items, cycle);
    Some(match &area.display {
        Display::Stages => stages_view(catalogue, area, &counting),
        Display::Count { activity_type, label } => AreaView::Count {
            label: label.clone(),
            n: counting.count(activity_type),
        },
        Display::Months { activity_type } => AreaView::Months {
            months: giving_months(items, activity_type, cycle),
        },
        Display::YesNo { activity_type, yes, no } => {
            let done = counting.has(activity_type, None);
            AreaView::YesNo {
                yes: done,
                label: if done { yes.clone() } else { no.clone() },
            }
        }
    })
}

/// The months in the cycle for which a counted entry of `activity_type` exists.
/// The month comes from the entry's value ("2026-10"), not the day it was logged.
pub fn giving_months(items: &[Item], activity_type: &str, cycle: &Cycle) -> BTreeSet<YearMonth> {
    items
        .iter()
        .filter(|i| i.state == ItemState::Counts && i.activity_type == activity_type)
        .filter_map(|i| YearMonth::parse(i.value.as_deref()?))
        .filter(|m| m.first_day().is_some_and(|d| cycle.contains(d)))
        .collect()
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
    }
}

/// e.g. "2 gospels · 3 verses · 0 other books" or "Served in: CG, Zone".
fn progress_text(catalogue: &Catalogue, area: &Area, counting: &Counting) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for rule in area.stages.iter().filter_map(|s| s.rule.as_ref()) {
        rule.visit(&mut |r| {
            let (activity_type, part) = match r {
                Rule::Count { activity_type, .. } => (activity_type, PartKind::Count),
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

/// The member's counted items inside the cycle, with the questions rules ask of them.
struct Counting<'a> {
    items: Vec<&'a Item>,
}

impl<'a> Counting<'a> {
    fn new(items: &'a [Item], cycle: &Cycle) -> Self {
        Counting {
            items: items
                .iter()
                .filter(|i| i.state == ItemState::Counts && cycle.contains(i.occurred_on))
                .collect(),
        }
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

    fn meets(&self, rule: &Rule) -> bool {
        match rule {
            Rule::Count { activity_type, n } => self.count(activity_type) >= *n,
            Rule::Distinct { activity_type, n } => self.distinct(activity_type) >= *n,
            Rule::Has { activity_type, value } => self.has(activity_type, value.as_deref()),
            Rule::AllOf(rules) => rules.iter().all(|r| self.meets(r)),
            Rule::OneOf(rules) => rules.iter().any(|r| self.meets(r)),
        }
    }
}

/// Case-insensitive, with runs of spaces collapsed: "  romans   12:1 " == "Romans 12:1".
fn normalise(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}
