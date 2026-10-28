//! What a member sees for each area, worked out from their items.

use std::collections::BTreeSet;
use std::fmt;

use time::OffsetDateTime;

use crate::catalogue::{Catalogue, Cycle};
use crate::events::{Event, Item};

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
    Count { label: String, n: usize },
    Months { months: BTreeSet<YearMonth> },
    YesNo { yes: bool, label: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    pub year: i32,
    pub month: u8,
}

impl YearMonth {
    /// Parses "YYYY-MM".
    pub fn parse(text: &str) -> Option<YearMonth> {
        let _ = text;
        todo!()
    }
}

impl fmt::Display for YearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

/// The view of one area for one member. `items` must belong to that member.
pub fn area_view(catalogue: &Catalogue, area_id: &str, items: &[Item], cycle: &Cycle) -> Option<AreaView> {
    let _ = (catalogue, area_id, items, cycle);
    todo!()
}

/// The months in the cycle for which a counted entry of `activity_type` exists.
pub fn giving_months(items: &[Item], activity_type: &str, cycle: &Cycle) -> BTreeSet<YearMonth> {
    let _ = (items, activity_type, cycle);
    todo!()
}

/// When anything was last logged for this member (by them or by their CGL).
pub fn last_updated(events: &[Event], subject_id: &str) -> Option<OffsetDateTime> {
    let _ = (events, subject_id);
    todo!()
}
