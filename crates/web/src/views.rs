//! Page models for the askama templates. Everything here is display-ready text.

use askama::Template;
use journey_core::{AreaView, Catalogue, Item, ItemState};
use time::Date;

/// Shared page chrome: dev picker bar, tabs, flash message, viewer.
pub struct Chrome {
    pub title: String,
    pub viewer_name: String,
    pub dev_picker: bool,
    pub flash: Option<String>,
    /// Tabs at the top; empty on pages outside the app (picker, errors, first-visit guide).
    pub tabs: Vec<Tab>,
}

pub struct Tab {
    pub label: &'static str,
    pub href: &'static str,
    /// Inline SVG from `icons`, rendered with `|safe`.
    pub icon: &'static str,
    pub active: bool,
}

/// Lucide icons (via Iconify, ISC licence, no attribution needed), one set for the whole app.
/// They draw with `currentColor`, so they take the colour of the text around them.
pub mod icons {
    pub const JOURNEY: &str = include_str!("../templates/icons/route.svg");
    pub const LOG: &str = include_str!("../templates/icons/circle-plus.svg");
    pub const MY_LOG: &str = include_str!("../templates/icons/list-checks.svg");
    pub const CONFIRM: &str = include_str!("../templates/icons/inbox.svg");
    pub const MEMBERS: &str = include_str!("../templates/icons/users.svg");
    pub const DELETE: &str = include_str!("../templates/icons/trash-2.svg");
    pub const CHEVRON: &str = include_str!("../templates/icons/chevron-down.svg");
    pub const SPROUT: &str = include_str!("../templates/icons/sprout.svg");
    pub const DONE: &str = include_str!("../templates/icons/circle-check.svg");
    pub const GUIDE: &str = include_str!("../templates/icons/book-open.svg");
    pub const LOCK: &str = include_str!("../templates/icons/lock.svg");
}

/// One row of the overview grid at the top of a journey.
pub struct OverviewRow {
    pub href: String,
    pub name: String,
    /// Stage dots; empty for areas shown as text instead.
    pub dots: Vec<bool>,
    /// For areas without stages, e.g. "5 PnP", "3 months", "Baptised".
    pub text: Option<String>,
    /// Stages reached, for screen readers.
    pub reached: usize,
}

pub struct Card {
    pub href: String,
    pub name: String,
    /// The verse text (quoted) and its reference, shown on separate lines.
    pub verse: Option<(String, String)>,
    pub note: Option<String>,
    /// Stage dots (filled = reached); empty for areas without stages.
    pub dots: Vec<bool>,
    pub headline: String,
    pub detail: Option<String>,
    pub next_step: Option<String>,
    pub waiting: Option<String>,
    /// Giving: (month label, given) for each month of the cycle so far.
    pub months: Vec<(String, bool)>,
}

#[derive(Template)]
#[template(path = "journey.html")]
pub struct JourneyPage {
    pub chrome: Chrome,
    pub heading: String,
    pub subtitle: String,
    pub log_href: String,
    pub back_href: Option<String>,
    /// The viewer's own journey: show "Your week" with check-in and quick-log buttons.
    pub own: bool,
    pub quick: Vec<QuickLog>,
    /// Design 007: the four stages, with the subject's overall stage marked.
    /// Empty when there are no staged areas.
    pub road: Vec<RoadStep>,
    /// "You're here" or "Daniel is here".
    pub here_label: String,
    /// The overall stage is 0: show "first step ahead" above the road.
    pub first_step_ahead: bool,
    pub overall_note: String,
    /// Design 007: the CG's shared focus, on a member's own page only.
    pub focus: Option<Vec<String>>,
    /// Design 012: the viewer's own current goals (named for the shared goal_list.html).
    pub current: Vec<GoalRow>,
    pub overview: Vec<OverviewRow>,
    pub cards: Vec<Card>,
}

pub struct QueueRow {
    pub id: String,
    pub what: String,
    pub when: String,
    pub waited: Option<String>,
    pub chat_note: Option<String>,
}

pub struct QueueGroup {
    pub member_id: String,
    pub name: String,
    pub confirm_all: usize,
    pub rows: Vec<QueueRow>,
}

pub struct MemberRow {
    pub href: String,
    pub name: String,
    /// Design 007, e.g. "Overall: Stage 1 · Starting out".
    pub overall: String,
    pub last_updated: String,
}

#[derive(Template)]
#[template(path = "cgl_home.html")]
pub struct CglHomePage {
    pub chrome: Chrome,
    pub first_name: String,
    pub groups: Vec<QueueGroup>,
}

#[derive(Template)]
#[template(path = "members.html")]
pub struct MembersPage {
    pub chrome: Chrome,
    pub members: Vec<MemberRow>,
    /// Design 007: the shared focus members of this CG see (`None` below the minimum size).
    pub focus: Option<Vec<String>>,
    /// Design 013: how the CG has moved this cycle (`None` below the minimum size).
    pub trend: Option<TrendView>,
    /// Design 008: the CG laid out area by area.
    pub areas: Vec<GroupCard>,
}

/// One area of the CGL's "Your CG by area" section.
pub struct GroupCard {
    pub name: String,
    /// e.g. "CG average: stage 1.4", "4 of 6 · Baptised".
    pub headline: String,
    pub strip: Option<Strip>,
    /// (label, first names), e.g. ("Stage 2 · Growing in devotion", "Daniel, Priya").
    pub rows: Vec<(String, String)>,
    pub note: Option<String>,
}

/// A dot strip: one unnamed dot per member at their stage, the CG average as a dashed line.
pub struct Strip {
    pub width: u32,
    pub height: u32,
    pub axis_y: u32,
    pub dots: Vec<(u32, u32)>,
    pub mean_x: u32,
    pub ticks: Vec<(u32, &'static str)>,
    pub label: String,
}

const STRIP_W: u32 = 300;
const STRIP_PAD: u32 = 20;
const STRIP_STEP: u32 = 65; // (300 − 2 × 20) / 4
const DOT_GAP: u32 = 14;

/// Lays out `counts[s]` dots above stage `s` (0–4), stacked bottom-up.
pub fn strip(counts: &[usize], mean: f64) -> Strip {
    let tallest = counts.iter().copied().max().unwrap_or(0).max(1) as u32;
    let axis_y = 10 + tallest * DOT_GAP;
    let x = |s: f64| STRIP_PAD + (s * STRIP_STEP as f64).round() as u32;
    let dots = counts
        .iter()
        .enumerate()
        .flat_map(|(s, &n)| (0..n as u32).map(move |k| (s, k)))
        .map(|(s, k)| (x(s as f64), axis_y - 7 - k * DOT_GAP))
        .collect();
    let total: usize = counts.iter().sum();
    Strip {
        width: STRIP_W,
        height: axis_y + 18,
        axis_y,
        dots,
        mean_x: x(mean),
        ticks: ["Start", "1", "2", "3", "4"]
            .into_iter()
            .enumerate()
            .map(|(s, t)| (x(s as f64), t))
            .collect(),
        label: format!("{total} members across stages 0 to 4; CG average stage {mean:.1}"),
    }
}

pub struct EntryRow {
    pub id: String,
    pub what: String,
    pub meta: String,
    pub chip: String,
    pub chip_class: &'static str,
    pub note: Option<String>,
    /// The member's reflection: set for the member, or for their CGL when shared (design 011).
    pub reflection: Option<String>,
    pub reflection_shared: bool,
    pub struck: bool,
    pub can_withdraw: bool,
    pub can_void: bool,
}

/// One entry on "My log": everything the member logged, newest first.
pub struct MyLogRow {
    pub id: String,
    pub area: String,
    pub what: String,
    pub meta: String,
    pub chip: String,
    pub chip_class: &'static str,
    pub note: Option<String>,
    pub reflection: Option<String>,
    pub reflection_shared: bool,
    pub can_delete: bool,
}

#[derive(Template)]
#[template(path = "mylog.html")]
pub struct MyLogPage {
    pub chrome: Chrome,
    pub rows: Vec<MyLogRow>,
}

#[derive(Template)]
#[template(path = "guide.html")]
pub struct GuidePage {
    pub chrome: Chrome,
    /// First visit: show "Start my journey" instead of the normal page.
    pub first_visit: bool,
}

#[derive(Template)]
#[template(path = "area.html")]
pub struct AreaPage {
    pub chrome: Chrome,
    pub title: String,
    pub back_href: String,
    pub here: String,
    /// The viewer is looking at their own entries (gets "Delete").
    pub own: bool,
    pub rows: Vec<EntryRow>,
}

pub struct PickGroup {
    pub area: String,
    pub types: Vec<(String, String)>,
}

#[derive(Template)]
#[template(path = "log_pick.html")]
pub struct LogPickPage {
    pub chrome: Chrome,
    pub heading: String,
    pub back_href: String,
    pub groups: Vec<PickGroup>,
}

#[derive(Template)]
#[template(path = "log_form.html")]
pub struct LogFormPage {
    /// Design 011: a member logging for themselves may share their reflection with their CG.
    pub show_share: bool,
    pub chrome: Chrome,
    pub heading: String,
    pub for_id: String,
    pub type_id: String,
    /// "pick", "text", "month" or "none".
    pub field_kind: &'static str,
    pub field_name: String,
    pub options: Vec<String>,
    pub placeholder: String,
    pub this_month: String,
    pub today: String,
    pub min_date: String,
    pub hint: String,
    pub request_key: String,
    pub back_href: String,
    /// Members logging for themselves can add a private reflection.
    pub show_reflection: bool,
}

/// A one-tap log button: posts straight to /log with today's date.
pub struct QuickLog {
    pub type_id: String,
    pub label: String,
    /// The month for Giving; empty for activities with no detail.
    pub value: String,
    pub request_key: String,
}

pub struct CheckinRow {
    pub type_id: String,
    pub label: String,
    /// "pick", "text", "month" or "none".
    pub field_kind: &'static str,
    pub options: Vec<String>,
    pub placeholder: String,
    /// Shared with the CGL before it counts.
    pub waits: bool,
    /// Giving already logged this month.
    pub done: bool,
}

#[derive(Template)]
#[template(path = "checkin.html")]
pub struct CheckinPage {
    pub chrome: Chrome,
    pub rows: Vec<CheckinRow>,
    pub this_month: String,
    pub month_name: String,
    pub request_key: String,
}

#[derive(Template)]
#[template(path = "dev_pick.html")]
pub struct DevPickPage {
    pub chrome: Chrome,
    pub people: Vec<(String, String, String)>,
}

#[derive(Template)]
#[template(path = "message.html")]
pub struct MessagePage {
    pub chrome: Chrome,
    pub heading: String,
    pub body: String,
}

// ---------------------------------------------------------------- helpers

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// "November 2026".
pub fn fmt_month(d: Date) -> String {
    format!("{} {}", d.month(), d.year())
}

pub fn fmt_date(d: Date) -> String {
    format!("{} {} {}", d.day(), MONTHS[d.month() as usize - 1], d.year())
}

pub fn flash_text(code: &str) -> Option<String> {
    Some(
        match code {
            "logged" => "Logged. It counts toward the journey.",
            "logged-wait" => "Logged. It's waiting to share with your CGL.",
            "logged-for" => "Logged. It counts straight away and shows who added it.",
            "already" => "That's already logged.",
            "confirmed" => "Confirmed.",
            "confirmed-all" => "Confirmed everything waiting (except items you want to chat about).",
            "chat" => "Note saved. The item stays open until you confirm it.",
            "withdrawn" => "Withdrawn. You can log it again any time.",
            "voided" => "Removed. A record that it was removed is kept.",
            "deleted" => "Deleted. Your journey has been updated.",
            "checkin" => "Thanks! Your week is logged.",
            "nothing" => "Tick at least one thing you did this week.",
            "changed" => "This item had already changed, so nothing was done.",
            _ => return None,
        }
        .to_string(),
    )
}

/// "Read a gospel – John", "Attended PnP".
pub fn describe(cat: &Catalogue, item: &Item) -> String {
    let label = cat
        .activity_type(&item.activity_type)
        .map_or(item.activity_type.as_str(), |t| t.label.as_str());
    match &item.value {
        Some(v) => format!("{label} – {v}"),
        None => label.to_string(),
    }
}

pub struct CardHead {
    pub href: String,
    pub name: String,
    pub verse: Option<String>,
    pub note: Option<String>,
    pub waiting: Option<String>,
}

pub const STAGE_NAMES: [&str; 4] = [
    "Starting out",
    "Growing in devotion",
    "Expanding your reach",
    "Becoming a multiplying disciple",
];

/// A home-screen card for one area. `months_in_cycle` lists the cycle's months so far (for Giving).
pub fn card(head: CardHead, view: AreaView, months_in_cycle: &[(i32, u8)]) -> Card {
    let mut card = Card {
        href: head.href,
        name: head.name,
        // Catalogue verses read "text — reference". Shown as two lines, no dash.
        verse: head.verse.map(|v| match v.split_once(" — ") {
            Some((text, reference)) => (format!("“{text}”"), reference.to_string()),
            None => (format!("“{v}”"), String::new()),
        }),
        note: head.note,
        dots: Vec::new(),
        headline: String::new(),
        detail: None,
        next_step: None,
        waiting: head.waiting,
        months: Vec::new(),
    };
    match view {
        AreaView::Stages {
            stage,
            next_step,
            progress,
            being_defined,
        } => {
            card.dots = (1..=4).map(|k| stage >= k).collect();
            card.headline = match stage {
                0 => "Your first step is ahead".to_string(),
                s => format!("Stage {s} · {}", STAGE_NAMES[s as usize - 1]),
            };
            card.detail = (!progress.is_empty()).then_some(progress);
            card.next_step = Some(match next_step {
                Some(_) if being_defined => "The next stage is still being defined.".to_string(),
                Some(s) => format!("Next step: {s}"),
                None => "You've walked every stage in this area.".to_string(),
            });
        }
        AreaView::Count { label, n } => card.headline = format!("{label}: {n}"),
        AreaView::YesNo { label, .. } => card.headline = label,
        AreaView::Months { months } => {
            card.months = months_in_cycle
                .iter()
                .map(|&(y, m)| {
                    (
                        MONTHS[m as usize - 1].to_string(),
                        months.iter().any(|g| g.year == y && g.month == m),
                    )
                })
                .collect();
            card.headline = match months.len() {
                0 => "No months logged yet".to_string(),
                1 => "Gave in 1 month this cycle".to_string(),
                n => format!("Gave in {n} months this cycle"),
            };
        }
    }
    card
}

pub fn chip(state: ItemState, cgl_first_name: &str) -> (String, &'static str) {
    match state {
        ItemState::Counts => ("Counts".into(), "counts"),
        ItemState::Pending => (format!("Waiting to share with {cgl_first_name}"), "wait"),
        ItemState::LetsChat => ("Let's chat".into(), "wait"),
        ItemState::Withdrawn => ("Withdrawn".into(), "gone"),
        ItemState::Voided => ("Removed".into(), "gone"),
    }
}

/// The overview grid row for a card already built.
pub fn overview_row(card: &Card) -> OverviewRow {
    let text = if !card.dots.is_empty() {
        None
    } else if !card.months.is_empty() {
        let n = card.months.iter().filter(|(_, given)| *given).count();
        Some(if n == 1 {
            "1 month".to_string()
        } else {
            format!("{n} months")
        })
    } else {
        // "PnP attended this cycle: 5" -> "5 PnP"; "Baptised" stays.
        Some(match card.headline.rsplit_once(": ") {
            Some((label, n)) => format!("{n} {}", label.split_whitespace().next().unwrap_or("")),
            None => card.headline.clone(),
        })
    };
    OverviewRow {
        href: card.href.clone(),
        name: card.name.clone(),
        dots: card.dots.clone(),
        text,
        reached: card.dots.iter().filter(|on| **on).count(),
    }
}

/// Design 011: a reflection someone in the CG chose to share.
pub struct SharedRow {
    pub who: String,
    pub what: String,
    pub when: String,
    pub text: String,
}

#[derive(Template)]
#[template(path = "cg.html")]
pub struct CgPage {
    pub chrome: Chrome,
    pub rows: Vec<SharedRow>,
}

/// Design 012: one goal, as its member sees it.
pub struct GoalRow {
    pub id: String,
    pub text: String,
    /// "This month", "This year", "November 2026", "2025".
    pub when: String,
    pub open: bool,
    pub done: bool,
}

#[derive(Template)]
#[template(path = "goals.html")]
pub struct GoalsPage {
    pub chrome: Chrome,
    pub current: Vec<GoalRow>,
    pub earlier: Vec<GoalRow>,
    pub back_href: String,
}

/// Design 013: the CG's trend through the cycle, for the CGL.
pub struct TrendView {
    pub chart: TrendChart,
    /// Plain-words summary, e.g. "More logged so far in November (12) than in October (9)."
    pub lines: Vec<String>,
}

/// Bars: entries logged per month. Line: the CG's growth (0–100%).
pub struct TrendChart {
    pub width: u32,
    pub height: u32,
    pub base_y: u32,
    /// (x, y, width, height) per month.
    pub bars: Vec<(u32, u32, u32, u32)>,
    /// SVG polyline points for growth, "x,y x,y …".
    pub line: String,
    pub dots: Vec<(u32, u32)>,
    pub labels: Vec<(u32, String)>,
    pub label: String,
}

const TREND_W: u32 = 300;
const TREND_PLOT_H: u32 = 90;
const TREND_TOP: u32 = 8;

/// Lays out the chart. `months` = (label, logged, growth 0–1 if anyone had joined).
pub fn trend_chart(months: &[(String, usize, Option<f64>)], label: String) -> TrendChart {
    let n = months.len().max(1) as u32;
    let slot = (TREND_W - 20) / n;
    let bar_w = (slot * 3 / 5).max(4);
    let most = months.iter().map(|m| m.1).max().unwrap_or(0).max(1) as f64;
    let base_y = TREND_TOP + TREND_PLOT_H;
    let cx = |i: usize| 10 + slot * i as u32 + slot / 2;
    let bars = months
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let h = ((m.1 as f64 / most) * (TREND_PLOT_H as f64 * 0.8)).round() as u32;
            (cx(i) - bar_w / 2, base_y - h, bar_w, h)
        })
        .collect();
    let dots: Vec<(u32, u32)> = months
        .iter()
        .enumerate()
        .filter_map(|(i, m)| {
            m.2.map(|g| (cx(i), base_y - (g.clamp(0.0, 1.0) * TREND_PLOT_H as f64).round() as u32))
        })
        .collect();
    TrendChart {
        width: TREND_W,
        height: base_y + 18,
        base_y,
        bars,
        line: dots
            .iter()
            .map(|(x, y)| format!("{x},{y}"))
            .collect::<Vec<_>>()
            .join(" "),
        dots,
        labels: months.iter().enumerate().map(|(i, m)| (cx(i), m.0.clone())).collect(),
        label,
    }
}

/// One stage on the overall-stage road (the same four stages as the guide).
pub struct RoadStep {
    pub n: u8,
    pub name: &'static str,
    pub reached: bool,
    pub here: bool,
}

/// The four stages with `overall` (0–4) marked.
pub fn road(overall: u8) -> Vec<RoadStep> {
    STAGE_NAMES
        .iter()
        .enumerate()
        .map(|(i, &name)| {
            let n = i as u8 + 1;
            RoadStep {
                n,
                name,
                reached: n <= overall,
                here: n == overall,
            }
        })
        .collect()
}
