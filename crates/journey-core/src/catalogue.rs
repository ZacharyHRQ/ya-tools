//! The catalogue: categories, activity types, stage rules, and quiz verses loaded from seed data.

use std::collections::HashSet;
use std::fmt;

use serde::Deserialize;

/// Number of stages in every staged category.
pub const STAGES: usize = 4;

/// A stage condition, built from seven rule kinds.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Rule {
    /// Always met, e.g. Membership stage 1 ("no requirement"). Written `rule = "always"`.
    Always,
    /// The mean score of a type's entries is at least `at_least` (e.g. Giving bands).
    /// The type must be a pick with `scores`. No entries means not met.
    Average {
        #[serde(rename = "type")]
        activity_type: String,
        at_least: f64,
    },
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

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    /// Shown as "Next step" while this stage is the next one to reach.
    pub next_step: String,
    /// The Library's "what to expect" line for this area at this stage.
    #[serde(default)]
    pub expect: Option<String>,
    /// `None` means the stage is still being defined.
    #[serde(default)]
    pub rule: Option<Rule>,
}

/// How a category is shown on the member's home screen.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Display {
    /// Four stages, worked out from `Area::stages`.
    Stages,
    /// A plain count of one activity type (e.g. PnP attended).
    Count { activity_type: String, label: String },
    /// Whether one activity has been logged (e.g. baptised).
    YesNo {
        activity_type: String,
        yes: String,
        no: String,
    },
}

/// The span of entries an area's stages count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Window {
    /// Only entries dated in the calendar year being looked at (domain §6).
    Year,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub verse: Option<String>,
    /// Shown as a small "being finalised" note.
    #[serde(default)]
    pub note: Option<String>,
    /// True for categories private to the member when `giving_visible_to_cgl` is off.
    #[serde(default)]
    pub member_only: bool,
    /// `None` counts all-time; `Some(Year)` restarts every 1 January.
    #[serde(default)]
    pub window: Option<Window>,
    /// False keeps the area out of overall stage, strengths / areas to grow, CG
    /// focus and CG trend (e.g. Membership, domain §5).
    #[serde(default = "yes")]
    pub in_overall: bool,
    pub display: Display,
    #[serde(default)]
    pub stages: Vec<Stage>,
}

fn yes() -> bool {
    true
}

/// The detail a member fills in when logging.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Field {
    Pick {
        options: Vec<String>,
        /// One number per option, for `average` rules (e.g. Giving bands).
        #[serde(default)]
        scores: Option<Vec<f64>>,
    },
    Text {
        #[serde(default)]
        placeholder: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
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
    #[serde(default)]
    pub retired: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuizVerse {
    pub reference: String,
    pub category: String,
    pub text: String,
    pub blank: String,
}

/// One of the four stages every staged area shares (domain §2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageInfo {
    pub name: String,
    /// One line on the stage's focus, shown on its Library card.
    pub line: String,
}

/// A memory verse in the Library (domain §2a).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryVerse {
    /// The area it belongs to, or e.g. "Graduation".
    pub label: String,
    pub reference: String,
    pub text: String,
}

/// Library copy that isn't tied to one area.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Library {
    /// Shown above the Library list of books.
    #[serde(default)]
    pub books_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Catalogue {
    /// Empty, or exactly `STAGES` entries.
    pub stages: Vec<StageInfo>,
    pub areas: Vec<Area>,
    pub activity_types: Vec<ActivityType>,
    pub quiz_verses: Vec<QuizVerse>,
    pub library: Library,
    pub library_verses: Vec<LibraryVerse>,
    pub giving_visible_to_cgl: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogueError {
    Toml(String),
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
    InvalidQuizVerse {
        reference: String,
    },
    WrongStageInfoCount {
        found: usize,
    },
    ScoresMismatch {
        activity_type: String,
    },
    NoScores {
        area: String,
        activity_type: String,
    },
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Toml(e) => write!(f, "catalogue is not valid TOML: {e}"),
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
            Self::InvalidQuizVerse { reference } => {
                write!(
                    f,
                    "quiz verse {reference:?} must have text containing its blank keyword"
                )
            }
            Self::WrongStageInfoCount { found } => {
                write!(f, "the catalogue lists {found} [[stages]]; it needs none or {STAGES}")
            }
            Self::ScoresMismatch { activity_type } => {
                write!(f, "activity type {activity_type:?} needs one score per option")
            }
            Self::NoScores { area, activity_type } => {
                write!(
                    f,
                    "area {area:?} averages {activity_type:?}, which is not a pick with scores"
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
    #[serde(default)]
    stages: Vec<StageInfo>,
    areas: Vec<Area>,
    #[serde(default)]
    activity_types: Vec<ActivityType>,
    #[serde(default)]
    quiz_verses: Vec<QuizVerse>,
    #[serde(default)]
    library: Library,
    #[serde(default)]
    library_verses: Vec<LibraryVerse>,
}

impl Catalogue {
    /// Parses and validates a catalogue. An invalid catalogue is an error, never a partial result.
    pub fn parse(text: &str) -> Result<Catalogue, CatalogueError> {
        let raw: RawCatalogue = toml::from_str(text).map_err(|e| CatalogueError::Toml(e.to_string()))?;
        let catalogue = Catalogue {
            stages: raw.stages,
            areas: raw.areas,
            activity_types: raw.activity_types,
            quiz_verses: raw.quiz_verses,
            library: raw.library,
            library_verses: raw.library_verses,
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

    /// "Starting Out" for stage 1, or "Stage n" if the catalogue lists no stages.
    pub fn stage_name(&self, stage: u8) -> String {
        stage
            .checked_sub(1)
            .and_then(|i| self.stages.get(i as usize))
            .map_or_else(|| format!("Stage {stage}"), |s| s.name.clone())
    }

    /// The score of a logged value of a pick type with scores (same matching as `has`).
    pub fn score(&self, activity_type: &str, value: &str) -> Option<f64> {
        let Some(Field::Pick {
            options,
            scores: Some(scores),
        }) = self.activity_type(activity_type).and_then(|t| t.field.as_ref())
        else {
            return None;
        };
        let wanted = normalise(value);
        options
            .iter()
            .position(|o| normalise(o) == wanted)
            .and_then(|i| scores.get(i).copied())
    }

    /// True if `area` is hidden from CGLs under the current `giving_visible_to_cgl` setting.
    pub fn is_member_only(&self, area: &Area) -> bool {
        area.member_only && !self.giving_visible_to_cgl
    }

    /// True if `type_id` belongs to a member-only category.
    pub fn is_member_only_type(&self, type_id: &str) -> bool {
        self.area_of(type_id)
            .and_then(|a| self.area(a))
            .is_some_and(|a| self.is_member_only(a))
    }

    fn validate(&self) -> Result<(), CatalogueError> {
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
        if !self.stages.is_empty() && self.stages.len() != STAGES {
            return Err(CatalogueError::WrongStageInfoCount {
                found: self.stages.len(),
            });
        }
        for t in &self.activity_types {
            if let Some(Field::Pick {
                options,
                scores: Some(scores),
            }) = &t.field
                && scores.len() != options.len()
            {
                return Err(CatalogueError::ScoresMismatch {
                    activity_type: t.id.clone(),
                });
            }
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
        for q in &self.quiz_verses {
            let ref_trim = q.reference.trim();
            let text_trim = q.text.trim();
            let blank_trim = q.blank.trim();
            if ref_trim.is_empty()
                || text_trim.is_empty()
                || blank_trim.is_empty()
                || !text_trim.to_lowercase().contains(&blank_trim.to_lowercase())
            {
                return Err(CatalogueError::InvalidQuizVerse {
                    reference: q.reference.clone(),
                });
            }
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
            Display::Count { activity_type, .. } | Display::YesNo { activity_type, .. } => {
                if !area.stages.is_empty() {
                    return Err(CatalogueError::StagesNotAllowed { area: area.id.clone() });
                }
                known(activity_type)?;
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
                        Some(Field::Pick { options, .. }) => Some(options),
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
                Rule::Average { activity_type, .. } => {
                    let scored = matches!(
                        self.activity_type(activity_type).and_then(|t| t.field.as_ref()),
                        Some(Field::Pick { scores: Some(_), .. })
                    );
                    if !scored {
                        problem = Some(CatalogueError::NoScores {
                            area: area.id.clone(),
                            activity_type: activity_type.clone(),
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
            | Rule::Has { activity_type, .. }
            | Rule::Average { activity_type, .. } = r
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

/// Case-insensitive, with runs of spaces collapsed: "  romans   12:1 " == "Romans 12:1".
pub(crate) fn normalise(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}
