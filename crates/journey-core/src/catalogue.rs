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
    YesNo {
        activity_type: String,
        yes: String,
        no: String,
    },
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
    Pick {
        options: Vec<String>,
    },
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
    /// Short form for tight spaces like quick-log buttons, e.g. "PnP".
    #[serde(default)]
    pub short_label: Option<String>,
    /// Used in progress text, e.g. "3 verses". Falls back to the id.
    #[serde(default)]
    pub progress_label: Option<String>,
    /// Singular form for a count of 1, e.g. "verse" for "verses".
    #[serde(default)]
    pub progress_label_one: Option<String>,
    #[serde(default)]
    pub hint: Option<String>,
    #[serde(default)]
    pub field: Option<Field>,
    #[serde(default)]
    pub needs_confirming: bool,
    /// Offered in the weekly check-in (things people typically do in a week or month).
    #[serde(default)]
    pub weekly: bool,
    /// Counts fresh each cycle, with pro-rated targets (design 006). Other types
    /// count whenever they happened.
    #[serde(default)]
    pub per_cycle: bool,
    #[serde(default)]
    pub retired: bool,
}

impl Area {
    /// A staged area whose rules use a per-cycle type, so its targets are pro-rated.
    pub fn is_pro_rated(&self, catalogue: &Catalogue) -> bool {
        matches!(self.display, Display::Stages)
            && self
                .stages
                .iter()
                .filter_map(|s| s.rule.as_ref())
                .flat_map(Rule::activity_types)
                .any(|t| catalogue.activity_type(t).is_some_and(|t| t.per_cycle))
    }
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
    UnknownArea {
        activity_type: String,
        area: String,
    },
    UnknownType {
        area: String,
        activity_type: String,
    },
    WrongStageCount {
        area: String,
        found: usize,
    },
    StagesNotAllowed {
        area: String,
    },
    RuleAfterUndefinedStage {
        area: String,
        stage: usize,
    },
    NeedsMonthField {
        area: String,
        activity_type: String,
    },
    CycleEndsBeforeStart,
    EmptyGroup {
        area: String,
    },
    RetiredType {
        area: String,
        activity_type: String,
    },
    UnknownValue {
        area: String,
        activity_type: String,
        value: String,
    },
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
                write!(
                    f,
                    "area {area:?} stage {stage} has a rule after a stage that is still being defined"
                )
            }
            Self::NeedsMonthField { area, activity_type } => {
                write!(f, "area {area:?} shows months but {activity_type:?} has no month field")
            }
            Self::CycleEndsBeforeStart => write!(f, "cycle ends before it starts"),
            Self::EmptyGroup { area } => write!(f, "area {area:?} has an empty all_of / one_of"),
            Self::RetiredType { area, activity_type } => {
                write!(
                    f,
                    "area {area:?} uses retired activity type {activity_type:?} in a rule"
                )
            }
            Self::UnknownValue {
                area,
                activity_type,
                value,
            } => {
                write!(
                    f,
                    "area {area:?} expects {activity_type:?} value {value:?}, which isn't one of its options"
                )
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
        let raw: RawCatalogue = toml::from_str(text).map_err(|e| CatalogueError::Toml(e.to_string()))?;
        let catalogue = Catalogue {
            cycle: Cycle {
                start: parse_date(&raw.cycle.start)?,
                end: parse_date(&raw.cycle.end)?,
            },
            areas: raw.areas,
            activity_types: raw.activity_types,
            giving_visible_to_cgl: raw.giving_visible_to_cgl,
        };
        catalogue.validate()?;
        Ok(catalogue)
    }

    pub fn area(&self, id: &str) -> Option<&Area> {
        self.areas.iter().find(|a| a.id == id)
    }

    pub fn activity_type(&self, id: &str) -> Option<&ActivityType> {
        self.activity_types.iter().find(|t| t.id == id)
    }

    /// The area an activity type belongs to.
    pub fn area_of(&self, activity_type: &str) -> Option<&str> {
        self.activity_type(activity_type).map(|t| t.area.as_str())
    }

    fn validate(&self) -> Result<(), CatalogueError> {
        if self.cycle.start > self.cycle.end {
            return Err(CatalogueError::CycleEndsBeforeStart);
        }
        let mut seen = HashSet::new();
        for id in self
            .areas
            .iter()
            .map(|a| &a.id)
            .chain(self.activity_types.iter().map(|t| &t.id))
        {
            if !seen.insert(id.as_str()) {
                return Err(CatalogueError::DuplicateId(id.clone()));
            }
        }
        for t in &self.activity_types {
            if self.area(&t.area).is_none() {
                return Err(CatalogueError::UnknownArea {
                    activity_type: t.id.clone(),
                    area: t.area.clone(),
                });
            }
        }
        for area in &self.areas {
            self.validate_area(area)?;
        }
        Ok(())
    }

    fn validate_area(&self, area: &Area) -> Result<(), CatalogueError> {
        let known = |activity_type: &str| {
            self.activity_type(activity_type)
                .ok_or_else(|| CatalogueError::UnknownType {
                    area: area.id.clone(),
                    activity_type: activity_type.to_string(),
                })
        };
        match &area.display {
            Display::Stages => {
                if area.stages.len() != STAGES {
                    return Err(CatalogueError::WrongStageCount {
                        area: area.id.clone(),
                        found: area.stages.len(),
                    });
                }
                let mut undefined_seen = false;
                for (i, stage) in area.stages.iter().enumerate() {
                    match &stage.rule {
                        None => undefined_seen = true,
                        Some(_) if undefined_seen => {
                            return Err(CatalogueError::RuleAfterUndefinedStage {
                                area: area.id.clone(),
                                stage: i + 1,
                            });
                        }
                        Some(rule) => {
                            for activity_type in rule.activity_types() {
                                if known(activity_type)?.retired {
                                    return Err(CatalogueError::RetiredType {
                                        area: area.id.clone(),
                                        activity_type: activity_type.to_string(),
                                    });
                                }
                            }
                            self.check_rule(area, rule)?;
                        }
                    }
                }
            }
            Display::Count { activity_type, .. }
            | Display::Months { activity_type }
            | Display::YesNo { activity_type, .. } => {
                if !area.stages.is_empty() {
                    return Err(CatalogueError::StagesNotAllowed { area: area.id.clone() });
                }
                let t = known(activity_type)?;
                if matches!(area.display, Display::Months { .. }) && t.field != Some(Field::Month) {
                    return Err(CatalogueError::NeedsMonthField {
                        area: area.id.clone(),
                        activity_type: activity_type.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Nested checks a rule needs beyond "its types exist".
    fn check_rule(&self, area: &Area, rule: &Rule) -> Result<(), CatalogueError> {
        let mut problem = None;
        rule.visit(&mut |r| {
            if problem.is_some() {
                return;
            }
            match r {
                Rule::AllOf(rules) | Rule::OneOf(rules) if rules.is_empty() => {
                    problem = Some(CatalogueError::EmptyGroup { area: area.id.clone() });
                }
                Rule::Has {
                    activity_type,
                    value: Some(value),
                } => {
                    let options = self.activity_type(activity_type).and_then(|t| match &t.field {
                        Some(Field::Pick { options }) => Some(options),
                        _ => None,
                    });
                    if options.is_some_and(|o| !o.contains(value)) {
                        problem = Some(CatalogueError::UnknownValue {
                            area: area.id.clone(),
                            activity_type: activity_type.clone(),
                            value: value.clone(),
                        });
                    }
                }
                _ => {}
            }
        });
        problem.map_or(Ok(()), Err)
    }
}

impl Rule {
    /// Every activity type this rule refers to, in order of first appearance.
    pub fn activity_types(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        self.visit(&mut |r| {
            if let Rule::Count { activity_type, .. }
            | Rule::Distinct { activity_type, .. }
            | Rule::Has { activity_type, .. } = r
                && !out.contains(&activity_type.as_str())
            {
                out.push(activity_type);
            }
        });
        out
    }

    /// Calls `f` on this rule and every rule nested inside it, depth-first.
    pub fn visit<'a>(&'a self, f: &mut dyn FnMut(&'a Rule)) {
        f(self);
        if let Rule::AllOf(rules) | Rule::OneOf(rules) = self {
            rules.iter().for_each(|r| r.visit(f));
        }
    }
}

fn parse_date(text: &str) -> Result<Date, CatalogueError> {
    Date::parse(text, format_description!("[year]-[month]-[day]"))
        .map_err(|_| CatalogueError::BadDate(text.to_string()))
}
