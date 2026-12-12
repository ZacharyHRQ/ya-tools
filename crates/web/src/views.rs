//! Page models for the askama templates. Everything here is display-ready text.

use askama::Template;
use journey_core::{AreaView, Catalogue, Item, ItemState, MemberInsights};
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
    pub const LIBRARY: &str = include_str!("../templates/icons/library.svg");
}

pub struct Card {
    pub href: String,
    pub name: String,
    /// The verse text (quoted) and its reference, shown on separate lines.
    pub verse: Option<(String, String)>,
    pub note: Option<String>,
    /// Stage dots (filled = reached); empty for areas without stages.
    pub dots: Vec<bool>,
    /// Stages reached, for screen readers and summary rows.
    pub reached: usize,
    /// Short summary for non-staged categories, e.g. "5 PnP", "3 months", "Baptised".
    pub summary_text: Option<String>,
    pub headline: String,
    /// Progress breakdown items for staged categories (e.g. "0 gospels", "2 verses").
    pub progress_parts: Vec<String>,
    pub next_step: Option<String>,
    pub waiting: Option<String>,
    /// Direct logging actions shown inside the expanded summary item.
    pub log_actions: Vec<(String, String)>,
}

pub struct OverallSummary {
    pub badge: String,
    pub headline: String,
    pub progress: String,
    pub started: bool,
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
    /// "You’re here" or "Daniel is here".
    pub here_label: String,
    /// Clear at-a-glance status for the overall stage card.
    pub overall_summary: Option<OverallSummary>,
    pub overall_note: String,
    /// Design 007: the CG's shared focus, on a member's own page only.
    pub focus: Option<Vec<String>>,
    /// Design 009: per-member category radar and personal insights.
    pub radar: Option<RadarChart>,
    /// Design 012: the viewer's own current goals (named for the shared goal_list.html).
    pub current: Vec<GoalRow>,
    pub cards: Vec<Card>,
}

pub struct RadarChart {
    pub width: u32,
    pub height: u32,
    pub cx: i32,
    pub cy: i32,
    pub rings: Vec<String>,
    pub spokes: Vec<(i32, i32)>,
    pub polygon: String,
    pub dots: Vec<(i32, i32, String)>,
    pub labels: Vec<(i32, i32, &'static str, String)>,
    pub strengths: Option<String>,
    pub areas_to_grow: Option<String>,
    pub aria_label: String,
}

fn short_radar_label(name: &str) -> &str {
    match name {
        "Growing in Word" => "Word",
        other => other,
    }
}

/// Design 009: spider/radar chart across one member's categories, with strengths and areas to grow.
pub fn radar_chart(insights: &MemberInsights) -> Option<RadarChart> {
    let n = insights.scores.len();
    if n < 3 {
        return None;
    }
    let width = 340;
    let height = 256;
    let cx = 170;
    let cy = 128;
    let max_r = 74.0_f64;
    let label_r = 90.0_f64;

    let point = |i: usize, r: f64| -> (i32, i32, f64, f64) {
        let angle = -std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * (i as f64) / (n as f64);
        let (sin, cos) = angle.sin_cos();
        let x = (cx as f64 + cos * r).round() as i32;
        let y = (cy as f64 + sin * r).round() as i32;
        (x, y, cos, sin)
    };

    let rings = [0.25, 0.5, 0.75, 1.0]
        .into_iter()
        .map(|frac| {
            (0..n)
                .map(|i| {
                    let (x, y, _, _) = point(i, max_r * frac);
                    format!("{x},{y}")
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();

    let spokes = (0..n)
        .map(|i| {
            let (x, y, _, _) = point(i, max_r);
            (x, y)
        })
        .collect();

    let mut poly_pts = Vec::with_capacity(n);
    let mut dots = Vec::with_capacity(n);
    let mut labels = Vec::with_capacity(n);
    let mut summary = Vec::with_capacity(n);

    for (i, score) in insights.scores.iter().enumerate() {
        let r = 6.0 + score.pct.clamp(0.0, 1.0) * (max_r - 6.0);
        let (dx, dy, _, _) = point(i, r);
        poly_pts.push(format!("{dx},{dy}"));
        let pct = (score.pct.clamp(0.0, 1.0) * 100.0).round() as u32;
        dots.push((dx, dy, format!("{} · {pct}%", score.name)));
        summary.push(format!("{} {pct}%", score.name));

        let (lx, ly_raw, cos, _) = point(i, label_r);
        let anchor = if cos > 0.25 {
            "start"
        } else if cos < -0.25 {
            "end"
        } else {
            "middle"
        };
        labels.push((lx, ly_raw + 4, anchor, short_radar_label(&score.name).to_string()));
    }

    Some(RadarChart {
        width,
        height,
        cx,
        cy,
        rings,
        spokes,
        polygon: poly_pts.join(" "),
        dots,
        labels,
        strengths: (!insights.strengths.is_empty()).then(|| insights.strengths.join(", ")),
        areas_to_grow: (!insights.areas_to_grow.is_empty()).then(|| insights.areas_to_grow.join(", ")),
        aria_label: format!("Category progress snapshot: {}", summary.join(", ")),
    })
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
    /// Design 007, e.g. "Overall: Stage 1 · Starting Out".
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
    /// (label, first names), e.g. ("Stage 2 · Growing in Devotion", "Daniel, Priya").
    pub rows: Vec<(String, String)>,
    pub note: Option<String>,
}

pub struct StripDot {
    pub x: u32,
    pub y: u32,
    pub name: String,
    pub stage_label: String,
}

/// A dot strip: one dot per member at their stage (with hover/tap name), the CG average as a dashed line.
pub struct Strip {
    pub width: u32,
    pub height: u32,
    pub axis_y: u32,
    pub dots: Vec<StripDot>,
    pub mean_x: u32,
    pub ticks: Vec<(u32, &'static str)>,
    pub label: String,
}

const STRIP_W: u32 = 300;
const STRIP_PAD: u32 = 20;
const STRIP_STEP: u32 = 65; // (300 − 2 × 20) / 4
const DOT_GAP: u32 = 14;

/// Lays out `by_stage[s]` dots above stage `s` (0–4), stacked bottom-up.
pub fn strip(by_stage: &[Vec<String>], mean: f64) -> Strip {
    let tallest = by_stage.iter().map(Vec::len).max().unwrap_or(0).max(1) as u32;
    let axis_y = 10 + tallest * DOT_GAP;
    let x = |s: f64| STRIP_PAD + (s * STRIP_STEP as f64).round() as u32;
    let dots = by_stage
        .iter()
        .enumerate()
        .flat_map(|(s, names)| {
            let stage_label = if s == 0 {
                "First step ahead".to_string()
            } else {
                format!("Stage {s} · {}", stage_name(s))
            };
            names.iter().enumerate().map(move |(k, name)| StripDot {
                x: x(s as f64),
                y: axis_y - 7 - k as u32 * DOT_GAP,
                name: name.clone(),
                stage_label: stage_label.clone(),
            })
        })
        .collect();
    let total: usize = by_stage.iter().map(Vec::len).sum();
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
    /// The four stage names, from the catalogue.
    pub stages: Vec<String>,
    pub area_count: usize,
}

/// Design 015: the Library's sections, for its sub-navigation.
pub struct LibraryNav {
    pub label: &'static str,
    pub href: &'static str,
    pub current: bool,
}

/// The Library sub-navigation with `active` (an href) marked current.
pub fn library_nav(active: &str) -> Vec<LibraryNav> {
    [
        ("Stages", "/library"),
        ("Memory verses", "/library/verses"),
        ("Books", "/library/books"),
        ("Quiz", "/quiz"),
    ]
    .into_iter()
    .map(|(label, href)| LibraryNav {
        label,
        href,
        current: href == active,
    })
    .collect()
}

pub struct StageCard {
    pub n: u8,
    pub name: String,
    pub line: String,
}

#[derive(Template)]
#[template(path = "library.html")]
pub struct LibraryPage {
    pub chrome: Chrome,
    pub nav: Vec<LibraryNav>,
    pub stages: Vec<StageCard>,
}

#[derive(Template)]
#[template(path = "library_stage.html")]
pub struct LibraryStagePage {
    pub chrome: Chrome,
    pub stage: StageCard,
    /// (area name, what to expect), in catalogue order.
    pub areas: Vec<(String, String)>,
    pub prev: Option<u8>,
    pub next: Option<u8>,
}

pub struct VerseRow {
    pub label: String,
    pub reference: String,
    pub text: String,
}

#[derive(Template)]
#[template(path = "library_verses.html")]
pub struct LibraryVersesPage {
    pub chrome: Chrome,
    pub nav: Vec<LibraryNav>,
    pub verses: Vec<VerseRow>,
}

#[derive(Template)]
#[template(path = "library_books.html")]
pub struct LibraryBooksPage {
    pub chrome: Chrome,
    pub nav: Vec<LibraryNav>,
    pub gospels: Vec<String>,
    pub note: Option<String>,
    pub books: Vec<String>,
}

/// Design 015: one year of a per-year area, e.g. ("2026 · this year", "Stage 2 · Growing in Devotion").
pub struct YearRow {
    pub year: String,
    pub stage: String,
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
    /// Design 015: per-year areas only, newest first; empty otherwise.
    pub years: Vec<YearRow>,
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
    /// "pick", "text" or "none".
    pub field_kind: &'static str,
    pub field_name: String,
    pub options: Vec<String>,
    pub placeholder: String,
    pub today: String,
    pub min_date: String,
    pub hint: String,
    pub request_key: String,
    pub back_href: String,
    /// Members logging for themselves can add a reflection.
    pub show_reflection: bool,
}

/// A one-tap log button: posts straight to /log with today's date.
pub struct QuickLog {
    pub type_id: String,
    pub label: String,
    pub value: String,
    pub request_key: String,
}

pub struct CheckinRow {
    pub type_id: String,
    pub label: String,
    /// "pick", "text" or "none".
    pub field_kind: &'static str,
    pub options: Vec<String>,
    pub placeholder: String,
    /// Shared with the CGL before it counts.
    pub waits: bool,
}

#[derive(Template)]
#[template(path = "checkin.html")]
pub struct CheckinPage {
    pub chrome: Chrome,
    pub rows: Vec<CheckinRow>,
    pub request_key: String,
}

pub struct QuizVerseRow {
    pub reference: String,
    pub category: String,
    pub text: String,
    pub blank: String,
}

#[derive(Template)]
#[template(path = "quiz.html")]
pub struct QuizPage {
    pub chrome: Chrome,
    pub nav: Vec<LibraryNav>,
    pub verses: Vec<QuizVerseRow>,
    pub my_verses: Vec<String>,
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
    pub log_actions: Vec<(String, String)>,
}

/// The catalogue's name for stage `n` (1–4), e.g. "Starting Out".
pub fn stage_name(n: usize) -> &'static str {
    n.checked_sub(1)
        .and_then(|i| crate::catalogue().stages.get(i))
        .map_or("", |s| s.name.as_str())
}

/// "This year" for `year == this_year`, else "In 2025".
pub fn period_label(year: i32, this_year: i32) -> String {
    if year == this_year {
        "This year".into()
    } else {
        format!("In {year}")
    }
}

/// A home-screen card for one category. `this_year` labels per-year areas.
pub fn card(head: CardHead, view: AreaView, this_year: i32) -> Card {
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
        reached: 0,
        summary_text: None,
        headline: String::new(),
        progress_parts: Vec::new(),
        next_step: None,
        waiting: head.waiting,
        log_actions: head.log_actions,
    };
    match view {
        AreaView::Stages {
            stage,
            next_step,
            progress,
            being_defined,
            year,
        } => {
            card.dots = (1..=4).map(|k| stage >= k).collect();
            card.headline = match stage {
                0 => "Your first step is ahead".to_string(),
                s => format!("Stage {s} · {}", stage_name(s as usize)),
            };
            card.progress_parts = if progress.is_empty() {
                Vec::new()
            } else {
                progress.split(" · ").map(str::to_string).collect()
            };
            // Per-year areas (domain §6) say which year they count.
            if let Some(y) = year {
                card.progress_parts.insert(0, period_label(y, this_year));
            }
            card.next_step = Some(match next_step {
                Some(_) if being_defined => "The next stage is still being defined.".to_string(),
                Some(s) => format!("Next step: {s}"),
                None => "You’ve walked every stage in this category.".to_string(),
            });
        }
        AreaView::Count { label, n } => card.headline = format!("{label}: {n}"),
        AreaView::YesNo { label, .. } => card.headline = label,
    }
    card.reached = card.dots.iter().filter(|on| **on).count();
    card.summary_text = if !card.dots.is_empty() {
        None
    } else {
        // "PnP attended: 5" -> "5 PnP"; "Baptised" stays.
        Some(match card.headline.rsplit_once(": ") {
            Some((label, n)) => format!("{n} {}", label.split_whitespace().next().unwrap_or("")),
            None => card.headline.clone(),
        })
    };
    card
}

pub fn chip(state: ItemState, cgl_first_name: &str) -> (String, &'static str) {
    match state {
        ItemState::Counts => ("Counts".into(), "counts"),
        ItemState::Pending => (format!("Waiting to share with {cgl_first_name}"), "wait"),
        ItemState::LetsChat => ("Let’s chat".into(), "wait"),
        ItemState::Withdrawn => ("Withdrawn".into(), "gone"),
        ItemState::Voided => ("Removed".into(), "gone"),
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
    pub name: String,
    pub reached: bool,
    pub here: bool,
    pub next: bool,
}

/// The four stages with `overall` (0–4) marked.
pub fn road(overall: u8) -> Vec<RoadStep> {
    (1..=4u8)
        .map(|n| {
            let name = stage_name(n as usize).to_string();
            RoadStep {
                n,
                name,
                reached: n <= overall,
                here: n == overall,
                next: overall < 4 && n == overall + 1,
            }
        })
        .collect()
}
