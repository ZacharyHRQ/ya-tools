//! The catalogue: areas, activity types and stage rules, loaded from seed data.

use std::collections::HashSet;
use std::fmt;

use serde::Deserialize;
use time::Date;
use time::macros::format_description;

/// Number of stages in every staged area.
pub const STAGES: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cycle {
    pub start: Date,
    pub end: Date,
}

impl Cycle {
    pub fn contains(&self, day: Date) -> bool {
        self.start <= day && day <= self.end
    }
}

/// A stage condition, built from five rule kinds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Rule {
    /// At least `n` entries of a type.
    Count {
        #[serde(rename = "type")]
        activity_type: String,
        n: usize,
    },
    /// At least `n` different values of a type (case- and space-insensitive).
    Distinct {
        #[serde(rename = "type")]
        activity_type: String,
        n: usize,
    },
    /// At least one entry of a type, optionally with a given value.
    Has {
        #[serde(rename = "type")]
        activity_type: String,
        #[serde(default)]
        value: Option<String>,
    },
    AllOf(Vec<Rule>),
    OneOf(Vec<Rule>),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    /// Shown as "Next step" while this stage is the next one to reach.
    pub next_step: String,
    /// `None` means the stage is still being defined.
    #[serde(default)]
    pub rule: Option<Rule>,
}

/// How an area is shown on the member's home screen.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Display {
    /// Four stages, worked out from `Area::stages`.
    Stages,
    /// A plain count of one activity type (e.g. PnP attended).
    Count { activity_type: String, label: String },
    /// The months given in the cycle (Giving).
    Months { activity_type: String },
    /// Whether one activity has been logged (e.g. baptised).
    YesNo { activity_type: String, yes: String, no: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub verse: Option<String>,
    /// Shown as a small "being finalised" note.
    #[serde(default)]
    pub note: Option<String>,
    pub display: Display,
    #[serde(default)]
    pub stages: Vec<Stage>,
}

/// The detail a member fills in when logging.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Field {
    Pick { options: Vec<String> },
    Text {
        #[serde(default)]
        placeholder: Option<String>,
    },
    Month,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityType {
    /// Permanent id: retire, never delete or reuse.
    pub id: String,
    pub area: String,
    pub label: String,
    /// Used in progress text, e.g. "3 verses". Falls back to the id.
    #[serde(default)]
    pub progress_label: Option<String>,
    #[serde(default)]
    pub hint: Option<String>,
    #[serde(default)]
    pub field: Option<Field>,
    #[serde(default)]
    pub needs_confirming: bool,
    #[serde(default)]
    pub retired: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalogue {
    pub cycle: Cycle,
    pub areas: Vec<Area>,
    pub activity_types: Vec<ActivityType>,
    pub giving_visible_to_cgl: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogueError {
    Toml(String),
    BadDate(String),
    DuplicateId(String),
    UnknownArea { activity_type: String, area: String },
    UnknownType { area: String, activity_type: String },
    WrongStageCount { area: String, found: usize },
    StagesNotAllowed { area: String },
    RuleAfterUndefinedStage { area: String, stage: usize },
    NeedsMonthField { area: String, activity_type: String },
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Toml(e) => write!(f, "catalogue is not valid TOML: {e}"),
            Self::BadDate(d) => write!(f, "cycle date {d:?} is not YYYY-MM-DD"),
            Self::DuplicateId(id) => write!(f, "id {id:?} is used more than once"),
            Self::UnknownArea { activity_type, area } => {
                write!(f, "activity type {activity_type:?} names unknown area {area:?}")
            }
            Self::UnknownType { area, activity_type } => {
                write!(f, "area {area:?} names unknown activity type {activity_type:?}")
            }
            Self::WrongStageCount { area, found } => {
                write!(f, "area {area:?} has {found} stages; staged areas need {STAGES}")
            }
            Self::StagesNotAllowed { area } => write!(f, "area {area:?} is not staged but lists stages"),
            Self::RuleAfterUndefinedStage { area, stage } => {
                write!(f, "area {area:?} stage {stage} has a rule after a stage that is still being defined")
            }
            Self::NeedsMonthField { area, activity_type } => {
                write!(f, "area {area:?} shows months but {activity_type:?} has no month field")
            }
        }
    }
}

impl std::error::Error for CatalogueError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCatalogue {
    #[serde(default)]
    giving_visible_to_cgl: bool,
    cycle: RawCycle,
    areas: Vec<Area>,
    #[serde(default)]
    activity_types: Vec<ActivityType>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCycle {
    start: String,
    end: String,
}

impl Catalogue {
    /// Parses and validates a catalogue. An invalid catalogue is an error, never a partial result.
    pub fn parse(text: &str) -> Result<Catalogue, CatalogueError> {
        let _ = (text, HashSet::<&str>::new(), format_description!("[year]-[month]-[day]"));
        todo!()
    }

    pub fn area(&self, id: &str) -> Option<&Area> {
        self.areas.iter().find(|a| a.id == id)
    }

    pub fn activity_type(&self, id: &str) -> Option<&ActivityType> {
        self.activity_types.iter().find(|t| t.id == id)
    }
}
