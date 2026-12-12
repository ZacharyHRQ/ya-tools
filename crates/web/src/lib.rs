//! The Worker: routes, request context and handlers (design 004, item 12).
//!
//! Every handler follows the same steps: resolve who is asking, work out their
//! scope from current CG memberships, load events, check `can()` (404 if
//! refused), then render or append and redirect.

mod actor;
mod store;
mod views;

use std::collections::HashMap;
use std::sync::OnceLock;

use askama::Template;
use journey_core::{
    Action, ActivityType, Actor, AreaView, Basis, Catalogue, CgFocus, Event, EventKind, FOCUS_MIN_MEMBERS, Field, Goal,
    GoalEvent, GoalEventKind, GoalState, GroupArea, GroupMember, Horizon, Item, ItemState, Role, SEED_CATALOGUE, Scope,
    Source, TrendMonth, Window, YearMonth, active_years, area_view, can, cg_focus, cg_trend, confirm_all_candidates,
    group_area, last_updated, member_insights, moved_up, overall_stage, replay, replay_goals,
};
use time::{Date, OffsetDateTime, UtcOffset};
use worker::{Env, Headers, Method, Request, Response, Result, console_error, console_log, event};

use crate::store::{Appended, Person, Store};
use crate::views::*;

const WAITING_NUDGE_DAYS: i64 = 21;

fn catalogue() -> &'static Catalogue {
    static CATALOGUE: OnceLock<Catalogue> = OnceLock::new();
    CATALOGUE.get_or_init(|| Catalogue::parse(SEED_CATALOGUE).expect("seed catalogue is validated by tests"))
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: worker::Context) -> Result<Response> {
    let started = worker::Date::now().as_millis();
    let method = req.method().to_string();
    let path = req.path();
    let quiet = path.starts_with("/icons/") || path == "/manifest.webmanifest" || path == "/apple-touch-icon.png";
    let (mut response, failed) = match route(req, &env).await {
        Ok(response) => (response, false),
        Err(e) => {
            let took = worker::Date::now().as_millis().saturating_sub(started);
            console_error!(
                "{{\"event\":\"http_error\",\"method\":\"{}\",\"path\":\"{}\",\"status\":500,\"dur_ms\":{took},\"error\":\"{}\"}}",
                json_escape(&method),
                json_escape(&path),
                json_escape(&e.to_string())
            );
            (
                message(500, "Something went wrong", "Please try again in a moment.")?,
                true,
            )
        }
    };
    // Lets the browser's network panel (and tests) see how long the Worker itself took.
    let took = worker::Date::now().as_millis().saturating_sub(started);
    if !quiet && !failed {
        console_log!(
            "{{\"event\":\"http_request\",\"method\":\"{}\",\"path\":\"{}\",\"status\":{},\"dur_ms\":{took}}}",
            json_escape(&method),
            json_escape(&path),
            response.status_code()
        );
    }
    response
        .headers_mut()
        .set("Server-Timing", &format!("app;dur={took}"))?;
    Ok(response)
}

async fn health(env: &Env) -> Result<Response> {
    let started = worker::Date::now().as_millis();
    let (status, label, db_state) = match env.d1("DB") {
        Ok(db) => match Store::new(db).ping().await {
            Ok(()) => (200, "ok", "ok"),
            Err(_) => (503, "degraded", "error"),
        },
        Err(_) => (503, "degraded", "not_configured"),
    };
    let dur = worker::Date::now().as_millis().saturating_sub(started);
    let body = format!("{{\"status\":\"{label}\",\"db\":\"{db_state}\",\"dur_ms\":{dur}}}");
    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
    headers.set("Cache-Control", "no-store")?;
    Ok(Response::ok(body)?.with_status(status).with_headers(headers))
}

async fn route(mut req: Request, env: &Env) -> Result<Response> {
    // Installable-app files are public and identical for everyone.
    if let Some(response) = app_assets(&req)? {
        return Ok(response);
    }
    if req.method() == Method::Get && req.path() == "/health" {
        return health(env).await;
    }
    if !actor::picker_enabled(env) {
        return message(
            503,
            "Sign-in is not ready yet",
            "This app is being set up. Please check back soon.",
        );
    }
    let url = req.url()?;
    let path = url.path().to_string();
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let flash = query.get("m").and_then(|m| flash_text(m));
    let store = Store::new(env.d1("DB")?);

    match (req.method(), segments.as_slice()) {
        (Method::Get, ["dev", "as"]) => return dev_picker(&store).await,
        (Method::Get, ["dev", "as", id]) => {
            return match store.person(id).await? {
                Some(p) => redirect("/", Some(&actor::set_cookie(&p.id))),
                None => not_found(),
            };
        }
        _ => {}
    }

    let Some(app) = App::load(&req, env, store).await? else {
        return redirect("/dev/as", None);
    };
    match (req.method(), segments.as_slice()) {
        (Method::Get, []) if !actor::seen_guide(&req) => redirect("/guide?first=1", None),
        (Method::Get, []) => app.home(flash).await,
        (Method::Get, ["guide"]) => app.guide(query.contains_key("first")),
        (Method::Get, ["guide", "start"]) => redirect("/", Some(actor::SEEN_GUIDE_COOKIE)),
        (Method::Get, ["journey"]) => app.journey(&app.me.id.clone(), flash).await,
        (Method::Get, ["mylog"]) => app.my_log(flash).await,
        (Method::Get, ["quiz"]) => app.quiz().await,
        (Method::Get, ["library"]) => app.library(),
        (Method::Get, ["library", "stages", n]) => app.library_stage(n),
        (Method::Get, ["library", "verses"]) => app.library_verses(),
        (Method::Get, ["library", "books"]) => app.library_books(),
        (Method::Get, ["checkin"]) => app.checkin_form(flash),
        (Method::Post, ["checkin"]) => {
            let form = req.form_data().await?;
            app.checkin(&form).await
        }
        (Method::Get, ["members"]) => app.members().await,
        (Method::Get, ["cg"]) => app.cg().await,
        (Method::Get, ["goals"]) => app.goals_page().await,
        (Method::Post, ["goals"]) => {
            let form = req.form_data().await?;
            let field = |k: &str| form.get_field(k).unwrap_or_default();
            app.set_goal(&field("text"), &field("horizon")).await
        }
        (Method::Post, ["goals", id, action]) => app.close_goal(id, action).await,
        (Method::Get, ["members", id]) => app.journey(id, flash).await,
        (Method::Post, ["members", id, "confirm-all"]) => app.confirm_all(id).await,
        (Method::Get, ["areas", area]) => app.area(area, query.get("for").map(String::as_str), flash).await,
        (Method::Get, ["log"]) => {
            let for_id = query.get("for").cloned().unwrap_or_else(|| app.me.id.clone());
            let from_journey = query.get("from").is_some_and(|v| v == "journey");
            match query.get("type") {
                Some(t) => app.log_form(&for_id, t, from_journey).await,
                None => app.log_pick(&for_id).await,
            }
        }
        (Method::Post, ["log"]) => {
            let form = req.form_data().await?;
            let field = |k: &str| form.get_field(k).unwrap_or_default();
            // Quick-log buttons send neither: they mean "me" and "today".
            let for_id = Some(field("for"))
                .filter(|f| !f.is_empty())
                .unwrap_or_else(|| app.me.id.clone());
            app.log(
                &for_id,
                &field("type"),
                &field("value"),
                &field("date"),
                &field("request_key"),
                Reflection {
                    text: &field("reflection"),
                    share: field("share") == "cg",
                },
            )
            .await
        }
        (Method::Post, ["items", id, action]) => {
            let form = req.form_data().await?;
            let note = form.get_field("note").filter(|n| !n.trim().is_empty());
            let back = form.get_field("back").unwrap_or_default();
            app.item_action(id, action, note, &back).await
        }
        _ => not_found(),
    }
}

/// What a member wrote when logging, and whether they shared it with their CG (design 011).
struct Reflection<'a> {
    text: &'a str,
    share: bool,
}
/// "Overall: Stage 2 · Growing in Devotion and Service" (design 007).
fn overall_label(stage: Option<u8>) -> String {
    match stage {
        None => String::new(),
        Some(0) => "Overall: first step ahead".into(),
        Some(s) => format!("Overall: Stage {s} · {}", stage_name(s as usize)),
    }
}
/// The earliest date a lifetime milestone (not per cycle) may be logged with.
const EARLIEST_LIFETIME_DATE: Date = time::macros::date!(1950 - 01 - 01);
/// Everything known about the person asking, for one request.
struct App {
    store: Store,
    cat: &'static Catalogue,
    me: Person,
    actor: Actor,
    scope: Scope,
    /// Members this CGL leads today, sorted by name (empty for members).
    led: Vec<Person>,
    now: OffsetDateTime,
    /// The church's UTC offset; "today" and displayed dates use it.
    offset: UtcOffset,
    today: Date,
}

impl App {
    async fn load(req: &Request, env: &Env, store: Store) -> Result<Option<App>> {
        let Some(id) = actor::chosen_person(req) else {
            return Ok(None);
        };
        let offset_hours: i8 = env
            .var("CHURCH_UTC_OFFSET_HOURS")
            .map(|v| v.to_string())
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8);
        let now = OffsetDateTime::from_unix_timestamp_nanos(worker::Date::now().as_millis() as i128 * 1_000_000)
            .map_err(|e| worker::Error::RustError(e.to_string()))?;
        let offset = UtcOffset::from_hms(offset_hours, 0, 0).unwrap_or(UtcOffset::UTC);
        let today = now.to_offset(offset).date();
        // One round trip for both: members get an empty list back.
        let (me, led) = futures::join!(store.person(&id), store.led_members(&id, today));
        let Some(me) = me? else {
            return Ok(None);
        };
        let led = if me.role() == Role::Cgl { led? } else { Vec::new() };
        let actor = Actor {
            person_id: me.id.clone(),
            role: me.role(),
        };
        let scope = Scope {
            leads: led.iter().map(|p| p.id.clone()).collect(),
        };
        Ok(Some(App {
            store,
            cat: catalogue(),
            me,
            actor,
            scope,
            led,
            now,
            offset,
            today,
        }))
    }

    /// Page chrome with the tabs for the viewer's role; `active` is the current tab's href.
    fn chrome(&self, title: &str, flash: Option<String>, active: &str) -> Chrome {
        let tabs: &[(&'static str, &'static str, &'static str)] = match self.me.role() {
            Role::Member => &[
                ("My journey", "/", icons::JOURNEY),
                ("Log", "/log", icons::LOG),
                ("My log", "/mylog", icons::MY_LOG),
                ("Library", "/library", icons::LIBRARY),
                ("Our CG", "/cg", icons::MEMBERS),
            ],
            Role::Cgl => &[
                ("To confirm", "/", icons::CONFIRM),
                ("Members", "/members", icons::MEMBERS),
                ("My journey", "/journey", icons::JOURNEY),
                ("My log", "/mylog", icons::MY_LOG),
                ("Library", "/library", icons::LIBRARY),
                ("Our CG", "/cg", icons::SPROUT),
            ],
        };
        Chrome {
            title: title.to_string(),
            viewer_name: self.me.name.clone(),
            dev_picker: true,
            flash,
            tabs: tabs
                .iter()
                .map(|&(label, href, icon)| Tab {
                    label,
                    href,
                    icon,
                    active: href == active,
                })
                .collect(),
        }
    }

    fn guide(&self, first_visit: bool) -> Result<Response> {
        let mut chrome = self.chrome("Welcome", None, "");
        if first_visit {
            chrome.tabs.clear();
        }
        html(GuidePage {
            chrome,
            first_visit,
            stages: self.cat.stages.iter().map(|s| s.name.clone()).collect(),
            area_count: self.cat.areas.len(),
        })
    }

    /// Design 015: the Library's four stage cards.
    fn library(&self) -> Result<Response> {
        html(LibraryPage {
            chrome: self.chrome("Library", None, "/library"),
            nav: library_nav("/library"),
            stages: self.stage_cards(),
        })
    }

    fn stage_cards(&self) -> Vec<StageCard> {
        self.cat
            .stages
            .iter()
            .enumerate()
            .map(|(i, s)| StageCard {
                n: i as u8 + 1,
                name: s.name.clone(),
                line: s.line.clone(),
            })
            .collect()
    }

    /// Design 015: one stage across every staged area, in catalogue order.
    fn library_stage(&self, n: &str) -> Result<Response> {
        let Some(n) = n
            .parse::<u8>()
            .ok()
            .filter(|n| (1..=self.cat.stages.len() as u8).contains(n))
        else {
            return not_found();
        };
        let Some(stage) = self.stage_cards().into_iter().nth(n as usize - 1) else {
            return not_found();
        };
        let areas = self
            .cat
            .areas
            .iter()
            .filter_map(|a| {
                let s = a.stages.get(n as usize - 1)?;
                Some((a.name.clone(), s.expect.clone().unwrap_or_else(|| s.next_step.clone())))
            })
            .collect();
        html(LibraryStagePage {
            chrome: self.chrome(&format!("Stage {n} · {}", stage.name), None, "/library"),
            stage,
            areas,
            prev: (n > 1).then(|| n - 1),
            next: (n < self.cat.stages.len() as u8).then(|| n + 1),
        })
    }

    fn library_verses(&self) -> Result<Response> {
        html(LibraryVersesPage {
            chrome: self.chrome("Memory verses", None, "/library"),
            nav: library_nav("/library/verses"),
            verses: self
                .cat
                .library_verses
                .iter()
                .map(|v| VerseRow {
                    label: v.label.clone(),
                    reference: v.reference.clone(),
                    text: v.text.clone(),
                })
                .collect(),
        })
    }

    /// The Books page lists the `gospel` and `book` pick options, so the list exists once.
    fn library_books(&self) -> Result<Response> {
        let options = |id: &str| match self.cat.activity_type(id).and_then(|t| t.field.as_ref()) {
            Some(Field::Pick { options, .. }) => options.clone(),
            _ => Vec::new(),
        };
        html(LibraryBooksPage {
            chrome: self.chrome("Books to read", None, "/library"),
            nav: library_nav("/library/books"),
            gospels: options("gospel"),
            note: self.cat.library.books_note.clone(),
            books: options("book"),
        })
    }

    async fn quiz(&self) -> Result<Response> {
        let events = self.store.events_for(&[&self.me.id]).await?;
        let items = replay(&events);
        let mut my_verses = Vec::new();
        for item in &items {
            if item.activity_type == "verse"
                && !matches!(item.state, ItemState::Withdrawn | ItemState::Voided)
                && let Some(v) = &item.value
                && !my_verses
                    .iter()
                    .any(|existing: &String| existing.eq_ignore_ascii_case(v))
            {
                my_verses.push(v.clone());
            }
        }
        let verses = self
            .cat
            .quiz_verses
            .iter()
            .map(|v| QuizVerseRow {
                reference: v.reference.clone(),
                category: v.category.clone(),
                text: v.text.clone(),
                blank: v.blank.clone(),
            })
            .collect();
        html(QuizPage {
            chrome: self.chrome("Verse quiz", None, "/library"),
            nav: library_nav("/quiz"),
            verses,
            my_verses,
        })
    }

    /// The tab a page about `subject_id` belongs under.
    fn tab_for(&self, subject_id: &str) -> &'static str {
        match (subject_id == self.me.id, self.me.role()) {
            (true, Role::Member) => "/",
            (true, Role::Cgl) => "/journey",
            (false, _) => "/members",
        }
    }

    fn can(&self, action: Action, subject_id: &str, item: Option<&Item>) -> bool {
        can(&self.actor, &self.scope, action, subject_id, item, self.cat)
    }

    /// The person whose journey this is, if the viewer may see it. Viewers only ever
    /// see themselves or members they lead, both already loaded, so no query is needed.
    fn subject(&self, id: &str) -> Option<Person> {
        if !self.can(Action::ViewJourney, id, None) {
            return None;
        }
        std::iter::once(&self.me).chain(&self.led).find(|p| p.id == id).cloned()
    }

    async fn home(&self, flash: Option<String>) -> Result<Response> {
        if self.me.role() == Role::Cgl {
            self.cgl_home(flash).await
        } else {
            self.journey(&self.me.id, flash).await
        }
    }

    async fn journey(&self, subject_id: &str, flash: Option<String>) -> Result<Response> {
        let Some(subject) = self.subject(subject_id) else {
            return not_found();
        };
        let own = subject.id == self.me.id;
        let ids = [subject.id.as_str()];
        let (events, cgl) = futures::join!(self.store.events_for(&ids), self.store.cgl_of(&subject.id, self.today));
        let (items, cgl) = (replay(&events?), cgl?);
        let mut cards = Vec::new();
        let mut views = Vec::new();
        for area in &self.cat.areas {
            if self.cat.is_member_only(area) && !self.can(Action::ViewGiving, &subject.id, None) {
                continue;
            }
            let waiting = items
                .iter()
                .filter(|i| i.state.is_waiting() && self.cat.area_of(&i.activity_type) == Some(area.id.as_str()))
                .count();
            let waiting = match (waiting, own, &cgl) {
                (0, _, _) => None,
                (n, true, Some(c)) => Some(format!("{n} waiting to share with {}", c.first_name())),
                (n, true, None) => Some(format!("{n} waiting to share with your CGL")),
                (n, false, _) => Some(format!("{n} waiting for you to confirm")),
            };
            let log_actions = self
                .cat
                .activity_types
                .iter()
                .filter(|t| t.area == area.id && !t.retired)
                .map(|t| {
                    (
                        format!("/log?for={}&type={}&from=journey", subject.id, t.id),
                        t.label.clone(),
                    )
                })
                .collect();
            let head = CardHead {
                href: format!("/areas/{}?for={}", area.id, subject.id),
                name: area.name.clone(),
                verse: area.verse.clone(),
                note: area.note.clone(),
                waiting,
                log_actions,
            };
            if let Some(view) = area_view(self.cat, &area.id, &items, self.this_year()) {
                views.push((area.id.clone(), view.clone()));
                cards.push(card(head, view, self.today.year()));
            }
        }
        // Design 012: the viewer's own current goals. Goals are private to the member.
        let current = if own {
            self.goal_rows(&replay_goals(&self.store.goal_events(&self.me.id).await?))
                .0
        } else {
            Vec::new()
        };
        // Design 007: the shared focus is shown to members on their own page.
        let focus = if own && self.me.role() == Role::Member {
            self.member_focus().await?
        } else {
            None
        };
        // Domain §6: summaries carry last year's per-year stages, so 1 January never lowers them.
        let carried = self.member_views(&items, self.carried());
        let overall = overall_stage(self.cat, &carried);
        let overall_summary = overall.map(|ov| {
            let mut total = 0usize;
            let mut ready = 0usize;
            for (area_id, view) in &carried {
                let Some(area) = self.cat.area(area_id) else {
                    continue;
                };
                if self.cat.is_member_only(area) || !area.in_overall {
                    continue;
                }
                let AreaView::Stages { stage, .. } = view else {
                    continue;
                };
                let defined = area.stages.iter().take_while(|s| s.rule.is_some()).count();
                let effective = if *stage as usize >= defined { 4 } else { *stage };
                total += 1;
                if ov < 4 && effective > ov {
                    ready += 1;
                }
            }
            OverallSummary {
                badge: format!("Stage {ov} of 4"),
                headline: if ov == 0 {
                    "Before Stage 1".to_string()
                } else {
                    stage_name(ov as usize).to_string()
                },
                progress: if ov == 4 {
                    format!("All {total} categories at Stage 4")
                } else {
                    format!("{ready} of {total} categories at Stage {}", ov + 1)
                },
                started: ov > 0,
            }
        });
        let insights = member_insights(self.cat, &views, own || self.cat.giving_visible_to_cgl);
        let page = JourneyPage {
            chrome: self.chrome(&subject.name, flash, self.tab_for(&subject.id)),
            heading: if own {
                format!("Hi {}", subject.first_name())
            } else {
                subject.name.clone()
            },
            subtitle: if own {
                "Your Brighton Journey".into()
            } else {
                "Brighton Journey".into()
            },
            log_href: if own {
                "/log".into()
            } else {
                format!("/log?for={}", subject.id)
            },
            back_href: (!own).then(|| "/members".to_string()),
            own,
            quick: if own { self.quick_logs(&items) } else { Vec::new() },
            road: overall.map_or_else(Vec::new, road),
            here_label: if own {
                "You’re here".into()
            } else {
                format!("{} is here", subject.first_name())
            },
            overall_summary,
            overall_note: if own {
                "Your overall stage is your lowest category stage.".into()
            } else {
                format!(
                    "{}’s overall stage is their lowest category stage.",
                    subject.first_name()
                )
            },
            focus,
            radar: radar_chart(&insights),
            current,
            cards,
        };
        html(page)
    }

    async fn cgl_home(&self, flash: Option<String>) -> Result<Response> {
        let ids: Vec<&str> = self.led.iter().map(|p| p.id.as_str()).collect();
        let events = self.store.events_for(&ids).await?;
        let items = replay(&events);
        let mut groups = Vec::new();
        for person in &self.led {
            let rows: Vec<QueueRow> = items
                .iter()
                .filter(|i| i.subject_id == person.id && i.state.is_waiting())
                .map(|i| {
                    let days = (self.now - i.recorded_at).whole_days();
                    QueueRow {
                        id: i.id.clone(),
                        what: describe(self.cat, i),
                        when: fmt_date(i.occurred_on),
                        waited: (days >= WAITING_NUDGE_DAYS).then(|| format!("waiting {} weeks", days / 7)),
                        chat_note: i.chat_note.as_ref().map(|n| n.text.clone()),
                    }
                })
                .collect();
            if !rows.is_empty() {
                groups.push(QueueGroup {
                    member_id: person.id.clone(),
                    name: person.name.clone(),
                    confirm_all: confirm_all_candidates(&items, &person.id).len(),
                    rows,
                });
            }
        }
        html(CglHomePage {
            chrome: self.chrome("To confirm", flash, "/"),
            first_name: self.me.first_name().into(),
            groups,
        })
    }

    async fn members(&self) -> Result<Response> {
        if self.me.role() != Role::Cgl {
            return not_found();
        }
        let ids: Vec<&str> = self.led.iter().map(|p| p.id.as_str()).collect();
        let (events, joined) = futures::join!(self.store.events_for(&ids), self.store.joined_on_many(&ids));
        let (events, joined) = (events?, joined?);
        let items = replay(&events);
        let cg = self.group_members(&self.led, &joined);
        let groups = self.group_areas(&cg, &items, self.this_year());
        let focus =
            cg_focus(self.cat, &self.group_areas(&cg, &items, self.carried()), cg.len()).map(|f| self.focus_lines(&f));
        let trend = self.trend(&cg, &events);
        let members = self
            .led
            .iter()
            .map(|person| {
                let own: Vec<Item> = items.iter().filter(|i| i.subject_id == person.id).cloned().collect();
                let overall = overall_stage(self.cat, &self.member_views(&own, self.carried()));
                let last = last_updated(&events, &person.id).map(|t| fmt_date(self.local_date(t)));
                MemberRow {
                    href: format!("/members/{}", person.id),
                    name: person.name.clone(),
                    overall: overall_label(overall),
                    last_updated: last.map_or("Nothing logged yet".into(), |d| format!("Last updated {d}")),
                }
            })
            .collect();
        html(MembersPage {
            chrome: self.chrome("Members", None, "/members"),
            members,
            focus,
            trend,
            areas: self.group_cards(groups),
        })
    }

    /// Design 013: the CG's month-by-month trend (rolling 6-month window), for a CG
    /// of at least `FOCUS_MIN_MEMBERS` (smaller CGs swing too much on one person).
    fn trend(&self, cg: &[GroupMember], events: &[journey_core::Event]) -> Option<TrendView> {
        if cg.len() < FOCUS_MIN_MEMBERS {
            return None;
        }
        let total_end = self.today.year() * 12 + (self.today.month() as i32 - 1);
        let window_start = total_end - 5;
        let earliest_data = cg
            .iter()
            .map(|m| m.joined)
            .chain(events.iter().map(|e| self.local_date(e.recorded_at)))
            .map(|d| d.year() * 12 + (d.month() as i32 - 1))
            .min()
            .unwrap_or(total_end);
        let start = window_start.max(earliest_data).min(total_end);
        let mut months = Vec::new();
        for idx in start..=total_end {
            let y = idx.div_euclid(12);
            let m = (idx.rem_euclid(12) + 1) as u8;
            let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
            let next = Date::from_calendar_date(ny, time::Month::try_from(nm).ok()?, 1).ok()?;
            let cutoff = next.midnight().assume_offset(self.offset) - time::Duration::seconds(1);
            months.push((YearMonth { year: y, month: m }, cutoff.min(self.now)));
        }
        let trend = cg_trend(self.cat, cg, events, &months);
        let name = |t: &TrendMonth| time::Month::try_from(t.month.month).map_or(String::new(), |m| m.to_string());
        let mut lines = Vec::new();
        if let [.., prev, cur] = trend.as_slice() {
            let (c, p) = (cur.logged, prev.logged);
            lines.push(if c > p {
                format!(
                    "More logged so far in {} ({c}) than in {} ({p}).",
                    name(cur),
                    name(prev)
                )
            } else if c < p {
                format!(
                    "A quieter {} so far ({c}, after {p} in {}). Quiet months are normal.",
                    name(cur),
                    name(prev)
                )
            } else {
                format!("About as much logged in {} as in {} ({c}).", name(cur), name(prev))
            });
            let up: Vec<&str> = moved_up(prev, cur)
                .iter()
                .filter_map(|id| self.cat.area(id))
                .map(|a| a.name.as_str())
                .collect();
            if !up.is_empty() {
                lines.push(format!("Moved up since {}: {}.", name(prev), up.join(", ")));
            }
        }
        let points: Vec<(String, usize, Option<f64>)> = trend
            .iter()
            .map(|t| (name(t).chars().take(3).collect(), t.logged, t.growth))
            .collect();
        let label = format!(
            "Entries logged per month and the CG's growth, {} to {}",
            points.first().map_or("", |p| p.0.as_str()),
            points.last().map_or("", |p| p.0.as_str())
        );
        Some(TrendView {
            chart: trend_chart(&points, label),
            lines,
        })
    }

    /// `people` with their join dates (used for trend snapshots), in the same order.
    fn group_members(&self, people: &[Person], joined: &[(String, Date)]) -> Vec<GroupMember> {
        people
            .iter()
            .map(|p| GroupMember {
                id: p.id.clone(),
                joined: joined
                    .iter()
                    .find(|(id, _)| *id == p.id)
                    .map_or(self.today, |(_, d)| *d),
            })
            .collect()
    }

    /// Every shared category's spread across `members`, in catalogue order.
    fn group_areas(&self, members: &[GroupMember], items: &[Item], basis: Basis) -> Vec<(String, GroupArea)> {
        self.cat
            .areas
            .iter()
            .filter(|a| !self.cat.is_member_only(a))
            .filter_map(|a| Some((a.id.clone(), group_area(self.cat, &a.id, members, items, basis)?)))
            .collect()
    }

    /// One member's view of every category. `items` must be theirs only.
    fn member_views(&self, items: &[Item], basis: Basis) -> Vec<(String, AreaView)> {
        self.cat
            .areas
            .iter()
            .filter_map(|a| Some((a.id.clone(), area_view(self.cat, &a.id, items, basis)?)))
            .collect()
    }

    /// Domain §6: what area cards show (this calendar year for per-year areas).
    fn this_year(&self) -> Basis {
        Basis::Year(self.today.year())
    }

    /// Domain §6: what summaries use (the higher of this and last year).
    fn carried(&self) -> Basis {
        Basis::Carried(self.today.year())
    }

    /// Design 007: "Growing together in …" / "Room to grow together in …".
    fn focus_lines(&self, focus: &CgFocus) -> Vec<String> {
        let names = |ids: &[String]| {
            let names: Vec<&str> = ids
                .iter()
                .filter_map(|id| self.cat.area(id))
                .map(|a| a.name.as_str())
                .collect();
            names.join(" and ")
        };
        let mut lines = Vec::new();
        if !focus.growing.is_empty() {
            lines.push(format!("Growing together in: {}", names(&focus.growing)));
        }
        if !focus.room.is_empty() {
            lines.push(format!("Room to grow together in: {}", names(&focus.room)));
        }
        lines
    }

    /// Design 007: the shared focus of the member's own CG, or `None` for a CG
    /// below the minimum size. Only area names leave this function.
    async fn member_focus(&self) -> Result<Option<Vec<String>>> {
        let mates = self.store.cg_mates(&self.me.id, self.today).await?;
        if mates.len() < FOCUS_MIN_MEMBERS {
            return Ok(None);
        }
        let ids: Vec<&str> = mates.iter().map(|p| p.id.as_str()).collect();
        let (events, joined) = futures::join!(self.store.events_for(&ids), self.store.joined_on_many(&ids));
        let items = replay(&events?);
        let cg = self.group_members(&mates, &joined?);
        let groups = self.group_areas(&cg, &items, self.carried());
        Ok(cg_focus(self.cat, &groups, cg.len()).map(|f| self.focus_lines(&f)))
    }

    /// Design 008: the CGL's own CG, area by area. Only members this CGL leads
    /// today (`self.led`) are ever loaded, so nothing outside the CG can appear.
    fn group_cards(&self, groups: Vec<(String, GroupArea)>) -> Vec<GroupCard> {
        let first_names = |ids: &[String]| {
            ids.iter()
                .filter_map(|id| self.led.iter().find(|p| p.id == *id))
                .map(|p| p.first_name().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut cards = Vec::new();
        for (area_id, group) in groups {
            let Some(area) = self.cat.area(&area_id) else {
                continue;
            };
            if self.cat.is_member_only(area) {
                continue;
            }
            cards.push(match group {
                GroupArea::Stages {
                    by_stage,
                    mean,
                    defined,
                } => {
                    let mut rows: Vec<(String, String)> = (1..by_stage.len())
                        .filter(|&s| !by_stage[s].is_empty())
                        .map(|s| (format!("Stage {s} · {}", stage_name(s)), first_names(&by_stage[s])))
                        .collect();
                    if !by_stage[0].is_empty() {
                        rows.push(("First step ahead".into(), first_names(&by_stage[0])));
                    }
                    let stage_names: Vec<Vec<String>> = by_stage
                        .iter()
                        .map(|ids| {
                            ids.iter()
                                .filter_map(|id| self.led.iter().find(|p| p.id == *id))
                                .map(|p| p.name.clone())
                                .collect()
                        })
                        .collect();
                    GroupCard {
                        name: area.name.clone(),
                        headline: format!("CG average: stage {mean:.1}"),
                        strip: Some(strip(&stage_names, mean)),
                        rows,
                        note: match defined {
                            4.. => None,
                            3 => Some("Stage 4 is still being defined.".into()),
                            d => Some(format!("Stages {}–4 are still being defined.", d + 1)),
                        },
                    }
                }
                GroupArea::YesNo { yes_label, yes, no } => {
                    let mut rows = Vec::new();
                    if !yes.is_empty() {
                        rows.push((yes_label.clone(), first_names(&yes)));
                    }
                    if !no.is_empty() {
                        rows.push(("Not yet".into(), first_names(&no)));
                    }
                    GroupCard {
                        name: area.name.clone(),
                        headline: format!("{} of {} · {yes_label}", yes.len(), yes.len() + no.len()),
                        strip: None,
                        rows,
                        note: None,
                    }
                }
                GroupArea::Numbers { label, values } => GroupCard {
                    name: area.name.clone(),
                    headline: label,
                    strip: None,
                    rows: vec![(
                        String::new(),
                        values
                            .iter()
                            .map(|(id, n)| format!("{} {n}", first_names(std::slice::from_ref(id))))
                            .collect::<Vec<_>>()
                            .join(" · "),
                    )],
                    note: None,
                },
            });
        }
        cards
    }

    /// Design 012: (current, earlier) goal rows, newest first.
    fn goal_rows(&self, goals: &[Goal]) -> (Vec<GoalRow>, Vec<GoalRow>) {
        let (mut current, mut earlier) = (Vec::new(), Vec::new());
        for g in goals.iter().rev().filter(|g| g.state != GoalState::LetGo) {
            let is_current = g.is_current(self.today);
            let when = match (g.horizon, is_current) {
                (Horizon::Month, true) => "This month".to_string(),
                (Horizon::Year, true) => "This year".to_string(),
                (Horizon::Month, false) => YearMonth::parse(&g.period).map_or(g.period.clone(), |m| {
                    time::Month::try_from(m.month).map_or(g.period.clone(), |name| format!("{name} {}", m.year))
                }),
                (Horizon::Year, false) => g.period.clone(),
            };
            let row = GoalRow {
                id: g.id.clone(),
                text: g.text.clone(),
                when,
                open: g.state == GoalState::Open && is_current,
                done: g.state == GoalState::Done,
            };
            if is_current {
                current.push(row);
            } else {
                earlier.push(row);
            }
        }
        (current, earlier)
    }

    async fn goals_page(&self) -> Result<Response> {
        let goals = replay_goals(&self.store.goal_events(&self.me.id).await?);
        let (current, earlier) = self.goal_rows(&goals);
        let home = self.tab_for(&self.me.id);
        html(GoalsPage {
            chrome: self.chrome("Your goals", None, home),
            current,
            earlier,
            back_href: home.to_string(),
        })
    }

    async fn set_goal(&self, text: &str, horizon: &str) -> Result<Response> {
        let text: String = text.trim().chars().take(160).collect();
        let horizon = match horizon {
            "year" => Horizon::Year,
            _ => Horizon::Month,
        };
        if text.is_empty() {
            return message(400, "Please check that", "Please write your goal.");
        }
        let id = uuid::Uuid::new_v4().to_string();
        self.store
            .append_goal_event(&GoalEvent {
                id: id.clone(),
                goal_id: id,
                member_id: self.me.id.clone(),
                kind: GoalEventKind::Set,
                horizon: Some(horizon),
                period: Some(horizon.period(self.today)),
                text: Some(text),
                area: None,
                recorded_at: self.now,
            })
            .await?;
        redirect("/goals", None)
    }

    /// Done or "let it go", on the viewer's own open goal only.
    async fn close_goal(&self, goal_id: &str, action: &str) -> Result<Response> {
        let kind = match action {
            "done" => GoalEventKind::Done,
            "let-go" => GoalEventKind::LetGo,
            _ => return not_found(),
        };
        let goals = replay_goals(&self.store.goal_events(&self.me.id).await?);
        if !goals.iter().any(|g| g.id == goal_id && g.state == GoalState::Open) {
            return not_found();
        }
        self.store
            .append_goal_event(&GoalEvent {
                id: uuid::Uuid::new_v4().to_string(),
                goal_id: goal_id.into(),
                member_id: self.me.id.clone(),
                kind,
                horizon: None,
                period: None,
                text: None,
                area: None,
                recorded_at: self.now,
            })
            .await?;
        redirect("/goals", None)
    }

    /// Design 011: reflections shared in the viewer's CG, newest first.
    /// A member sees their current CG's members; a CGL sees the members they lead.
    /// Withdrawn or deleted entries take their reflection with them.
    async fn cg(&self) -> Result<Response> {
        let people = match self.me.role() {
            Role::Member => self.store.cg_mates(&self.me.id, self.today).await?,
            Role::Cgl => self.led.clone(),
        };
        let ids: Vec<&str> = people.iter().map(|p| p.id.as_str()).collect();
        let (events, shared) = futures::join!(self.store.events_for(&ids), self.store.shared_items(&ids));
        let shared = shared?;
        let mut items: Vec<Item> = replay(&events?)
            .into_iter()
            .filter(|i| shared.contains(&i.id) && i.reflection.is_some())
            .filter(|i| !matches!(i.state, ItemState::Withdrawn | ItemState::Voided))
            .collect();
        items.sort_by(|a, b| b.recorded_at.cmp(&a.recorded_at));
        let rows = items
            .iter()
            .map(|i| SharedRow {
                who: people
                    .iter()
                    .find(|p| p.id == i.subject_id)
                    .map_or("Someone".into(), |p| p.first_name().to_string()),
                what: describe(self.cat, i),
                when: fmt_date(i.occurred_on),
                text: i.reflection.clone().unwrap_or_default(),
            })
            .collect();
        html(CgPage {
            chrome: self.chrome("Our CG", None, "/cg"),
            rows,
        })
    }

    /// Everything the viewer logged for themselves, newest first, with Delete.
    async fn my_log(&self, flash: Option<String>) -> Result<Response> {
        let ids = [self.me.id.as_str()];
        let (events, cgl, shared) = futures::join!(
            self.store.events_for(&ids),
            self.store.cgl_of(&self.me.id, self.today),
            self.store.shared_items(&ids)
        );
        let (events, cgl, shared) = (events?, cgl?, shared?);
        let cgl_name = cgl
            .as_ref()
            .map_or("your CGL".to_string(), |c| c.first_name().to_string());
        let mut items: Vec<Item> = replay(&events)
            .into_iter()
            .filter(|i| !matches!(i.state, ItemState::Withdrawn | ItemState::Voided))
            .collect();
        items.sort_by(|a, b| (b.occurred_on, b.recorded_at).cmp(&(a.occurred_on, a.recorded_at)));
        let rows = items
            .iter()
            .map(|i| {
                let mut meta = vec![fmt_date(i.occurred_on)];
                if i.entered_by != i.subject_id {
                    meta.push(format!(
                        "added by {}",
                        if i.entered_by == cgl.as_ref().map_or("", |c| c.id.as_str()) {
                            cgl_name.as_str()
                        } else {
                            "your CGL"
                        }
                    ));
                }
                if i.confirmed_by.is_some() {
                    meta.push(format!("confirmed with {cgl_name}"));
                }
                let (chip, chip_class) = chip(i.state, &cgl_name);
                let area = self
                    .cat
                    .area_of(&i.activity_type)
                    .and_then(|a| self.cat.area(a))
                    .map_or(String::new(), |a| a.name.clone());
                MyLogRow {
                    id: i.id.clone(),
                    area,
                    what: describe(self.cat, i),
                    meta: meta.join(" · "),
                    chip,
                    chip_class,
                    note: i.chat_note.as_ref().map(|n| format!("{cgl_name}: “{}”", n.text)),
                    reflection: i.reflection.clone(),
                    reflection_shared: shared.contains(&i.id),
                    can_delete: self.can(Action::Withdraw, &self.me.id, Some(i))
                        || self.can(Action::Void, &self.me.id, Some(i)),
                }
            })
            .collect();
        html(MyLogPage {
            chrome: self.chrome("My log", flash, "/mylog"),
            rows,
        })
    }

    async fn area(&self, area_id: &str, for_id: Option<&str>, flash: Option<String>) -> Result<Response> {
        let subject_id = for_id.unwrap_or(&self.me.id);
        let Some(area) = self.cat.area(area_id) else {
            return not_found();
        };
        let Some(subject) = self.subject(subject_id) else {
            return not_found();
        };
        if self.cat.is_member_only(area) && !self.can(Action::ViewGiving, &subject.id, None) {
            return not_found();
        }
        let ids = [subject.id.as_str()];
        let (events, cgl, shared) = futures::join!(
            self.store.events_for(&ids),
            self.store.cgl_of(&subject.id, self.today),
            self.store.shared_items(&ids)
        );
        let (events, cgl, shared) = (events?, cgl?, shared?);
        // Names of everyone who acted on these items: usually just the member, their CGL
        // and the viewer. Only an unknown actor (e.g. a former CGL) needs a lookup.
        let mut names: HashMap<String, String> = std::iter::once(&self.me)
            .chain(&self.led)
            .chain(&cgl)
            .map(|p| (p.id.clone(), p.first_name().to_string()))
            .collect();
        if events.iter().any(|e| !names.contains_key(&e.actor_id)) {
            names.extend(
                self.store
                    .people()
                    .await?
                    .into_iter()
                    .map(|p| (p.id.clone(), p.first_name().to_string())),
            );
        }
        let name = |id: &str| names.get(id).cloned().unwrap_or_else(|| "someone".into());
        let cgl_name = cgl.map_or("your CGL".into(), |c| c.first_name().to_string());
        let mut items: Vec<Item> = replay(&events)
            .into_iter()
            .filter(|i| self.cat.area_of(&i.activity_type) == Some(area.id.as_str()))
            .collect();
        items.sort_by(|a, b| (b.occurred_on, b.recorded_at).cmp(&(a.occurred_on, a.recorded_at)));
        let rows = items
            .iter()
            .map(|i| {
                let mut meta = vec![fmt_date(i.occurred_on)];
                if i.entered_by != i.subject_id {
                    meta.push(format!("added by {}", name(&i.entered_by)));
                }
                if let Some(by) = &i.confirmed_by {
                    meta.push(format!("confirmed with {}", name(by)));
                }
                if let Some(v) = &i.voided {
                    meta.push(format!("removed by {}: {}", name(&v.by), v.text));
                }
                let (chip, chip_class) = chip(i.state, &cgl_name);
                EntryRow {
                    id: i.id.clone(),
                    what: describe(self.cat, i),
                    meta: meta.join(" · "),
                    chip,
                    chip_class,
                    note: i.chat_note.as_ref().map(|n| format!("{}: “{}”", name(&n.by), n.text)),
                    // Design 011: the CGL sees a reflection only when the member shared it.
                    reflection: if subject.id == self.me.id || shared.contains(&i.id) {
                        i.reflection.clone()
                    } else {
                        None
                    },
                    reflection_shared: shared.contains(&i.id),
                    struck: !i.state.is_waiting() && i.state != ItemState::Counts,
                    can_withdraw: self.can(Action::Withdraw, &subject.id, Some(i)),
                    can_void: self.can(Action::Void, &subject.id, Some(i)),
                }
            })
            .collect();
        let back_href = match (subject.id == self.me.id, self.me.role()) {
            (true, Role::Member) => "/".to_string(),
            (true, Role::Cgl) => "/journey".to_string(),
            (false, _) => format!("/members/{}", subject.id),
        };
        // Design 015: per-year areas show the stage reached in each year, newest first.
        let years = if area.window == Some(Window::Year) {
            let this = self.today.year();
            let mut ys = active_years(self.cat, &area.id, &items);
            if !ys.contains(&this) {
                ys.insert(0, this);
            }
            ys.into_iter()
                .filter_map(|y| {
                    let AreaView::Stages { stage, .. } = area_view(self.cat, &area.id, &items, Basis::Year(y))? else {
                        return None;
                    };
                    Some(YearRow {
                        year: if y == this {
                            format!("{y} · this year")
                        } else {
                            y.to_string()
                        },
                        stage: match stage {
                            0 => "First step ahead".into(),
                            s => format!("Stage {s} · {}", stage_name(s as usize)),
                        },
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        html(AreaPage {
            chrome: self.chrome(&area.name, flash, self.tab_for(&subject.id)),
            title: if subject.id == self.me.id {
                area.name.clone()
            } else {
                format!("{} · {}", area.name, subject.name)
            },
            back_href,
            here: format!("/areas/{}?for={}", area.id, subject.id),
            own: subject.id == self.me.id,
            years,
            rows,
        })
    }

    async fn log_pick(&self, for_id: &str) -> Result<Response> {
        let Some(subject) = self.subject(for_id) else {
            return not_found();
        };
        let own = subject.id == self.me.id;
        let giving_ok = self.can(Action::ViewGiving, &subject.id, None);
        let groups = self
            .cat
            .areas
            .iter()
            .filter(|a| giving_ok || !self.cat.is_member_only(a))
            .map(|a| PickGroup {
                area: a.name.clone(),
                types: self
                    .cat
                    .activity_types
                    .iter()
                    .filter(|t| t.area == a.id && !t.retired)
                    .map(|t| (format!("/log?for={}&type={}", subject.id, t.id), t.label.clone()))
                    .collect(),
            })
            .filter(|g| !g.types.is_empty())
            .collect();
        html(LogPickPage {
            chrome: self.chrome("Log", None, if own { "/log" } else { "/members" }),
            heading: if own {
                "What did you do?".into()
            } else {
                format!("Log for {}", subject.first_name())
            },
            back_href: if own {
                "/".into()
            } else {
                format!("/members/{}", subject.id)
            },
            groups,
        })
    }

    async fn log_form(&self, for_id: &str, type_id: &str, from_journey: bool) -> Result<Response> {
        let Some(subject) = self.subject(for_id) else {
            return not_found();
        };
        let Some(t) = self.cat.activity_type(type_id).filter(|t| !t.retired) else {
            return not_found();
        };
        if self.cat.is_member_only_type(type_id) && !self.can(Action::ViewGiving, &subject.id, None) {
            return not_found();
        }
        let own = subject.id == self.me.id;
        let (field_kind, options, placeholder) = match &t.field {
            None => ("none", Vec::new(), String::new()),
            Some(Field::Pick { options, .. }) => ("pick", options.clone(), String::new()),
            Some(Field::Text { placeholder }) => ("text", Vec::new(), placeholder.clone().unwrap_or_default()),
        };
        let cgl = self.store.cgl_of(&subject.id, self.today).await?;
        let mut hint = if t.needs_confirming && self.me.role() == Role::Member {
            format!(
                "You'll share this one with {} before it counts, usually at your monthly CG meeting.",
                cgl.as_ref().map_or("your CGL", |c| c.first_name())
            )
        } else if !own {
            format!(
                "This counts straight away and shows “added by {}” to {}.",
                self.me.first_name(),
                subject.first_name()
            )
        } else {
            "This counts straight away.".to_string()
        };
        if let Some(h) = &t.hint {
            hint = format!("{h} {hint}");
        }
        hint.push_str(" An earlier date is fine.");
        let field_name = match &t.field {
            Some(_) => "Detail".to_string(),
            None => String::new(),
        };
        html(LogFormPage {
            chrome: self.chrome(&t.label, None, if own { "/log" } else { "/members" }),
            heading: if own {
                t.label.clone()
            } else {
                format!("{} · for {}", t.label, subject.first_name())
            },
            for_id: subject.id.clone(),
            type_id: t.id.clone(),
            field_kind,
            field_name,
            options,
            placeholder,
            today: self.today.to_string(),
            min_date: EARLIEST_LIFETIME_DATE.to_string(),
            hint,
            request_key: uuid::Uuid::new_v4().to_string(),
            back_href: if from_journey {
                if own {
                    "/".into()
                } else {
                    format!("/members/{}", subject.id)
                }
            } else {
                format!("/log?for={}", subject.id)
            },
            show_reflection: own,
            show_share: own && self.me.role() == Role::Member,
        })
    }

    async fn log(
        &self,
        for_id: &str,
        type_id: &str,
        value: &str,
        date: &str,
        request_key: &str,
        reflection: Reflection<'_>,
    ) -> Result<Response> {
        let Reflection {
            text: reflection,
            share,
        } = reflection;
        let Some(subject) = self.subject(for_id) else {
            return not_found();
        };
        if !self.can(Action::Log, &subject.id, None) {
            return not_found();
        }
        let Some(t) = self.cat.activity_type(type_id).filter(|t| !t.retired) else {
            return not_found();
        };
        if self.cat.is_member_only_type(type_id) && !self.can(Action::ViewGiving, &subject.id, None) {
            return not_found();
        }
        let occurred_on = if date.is_empty() {
            Some(self.today)
        } else {
            store::parse_date(date)
        };
        let key = (!request_key.is_empty()).then(|| request_key.to_string());
        let event = match self.submission(&subject, t, value, occurred_on, key, reflection) {
            Ok(event) => event,
            Err(why) => return message(400, "Please check that", why),
        };
        let back = if subject.id == self.me.id {
            "/".to_string()
        } else {
            format!("/members/{}", subject.id)
        };
        let source = event.source;
        let appended = self.store.append(&event, 0).await?;
        // Design 011: only a member, for their own entry with a reflection, can share it.
        if share
            && matches!(appended, Appended::Inserted)
            && event.note.is_some()
            && subject.id == self.me.id
            && self.me.role() == Role::Member
        {
            self.store
                .share_reflection(&event.item_id, &subject.id, self.now)
                .await?;
        }
        let flash = match (subject.id == self.me.id, t.needs_confirming && source == Source::Member) {
            (false, _) => "logged-for",
            (true, true) => "logged-wait",
            (true, false) => "logged",
        };
        redirect(&with_flash(&back, flash), None)
    }

    /// Validates one entry and builds its `submitted` event. Shared by Log, quick log and the
    /// weekly check-in, so every path applies the same rules.
    fn submission(
        &self,
        subject: &Person,
        t: &ActivityType,
        value: &str,
        occurred_on: Option<Date>,
        request_key: Option<String>,
        reflection: &str,
    ) -> std::result::Result<Event, &'static str> {
        let value = value.trim();
        let value = match &t.field {
            None => None,
            Some(_) if value.is_empty() => return Err("Please fill in the detail."),
            Some(Field::Pick { options, .. }) if !options.iter().any(|o| o == value) => {
                return Err("Please pick one of the options.");
            }
            Some(_) => Some(value.chars().take(120).collect::<String>()),
        };
        let Some(occurred_on) = occurred_on.filter(|d| *d >= EARLIEST_LIFETIME_DATE && *d <= self.today) else {
            return Err("Please pick a date up to today.");
        };
        let own = subject.id == self.me.id;
        let id = uuid::Uuid::new_v4().to_string();
        Ok(Event {
            id: id.clone(),
            item_id: id,
            kind: EventKind::Submitted,
            subject_id: subject.id.clone(),
            actor_id: self.me.id.clone(),
            source: if self.me.role() == Role::Cgl {
                Source::Cgl
            } else {
                Source::Member
            },
            activity_type: Some(t.id.clone()),
            value,
            occurred_on: Some(occurred_on),
            recorded_at: self.now,
            requires_confirmation: t.needs_confirming,
            // Only a member logging for themselves can attach a reflection.
            note: (own && !reflection.trim().is_empty()).then(|| reflection.trim().chars().take(1000).collect()),
            request_key,
        })
    }

    /// The weekly check-in: everything people typically do in a week, on one screen.
    fn checkin_form(&self, flash: Option<String>) -> Result<Response> {
        let rows = self
            .cat
            .activity_types
            .iter()
            .filter(|t| t.weekly && !t.retired)
            .map(|t| {
                let (field_kind, options, placeholder) = match &t.field {
                    None => ("none", Vec::new(), String::new()),
                    Some(Field::Pick { options, .. }) => ("pick", options.clone(), String::new()),
                    Some(Field::Text { placeholder }) => ("text", Vec::new(), placeholder.clone().unwrap_or_default()),
                };
                CheckinRow {
                    type_id: t.id.clone(),
                    label: t.label.clone(),
                    field_kind,
                    options,
                    placeholder,
                    waits: t.needs_confirming && self.me.role() == Role::Member,
                }
            })
            .collect();
        html(CheckinPage {
            chrome: self.chrome("Weekly check-in", flash, self.tab_for(&self.me.id)),
            rows,
            request_key: uuid::Uuid::new_v4().to_string(),
        })
    }

    async fn checkin(&self, form: &worker::FormData) -> Result<Response> {
        let picked: Vec<String> = form
            .get_all("pick")
            .unwrap_or_default()
            .into_iter()
            .filter_map(|e| match e {
                worker::FormEntry::Field(v) => Some(v),
                _ => None,
            })
            .collect();
        if picked.is_empty() {
            return redirect("/checkin?m=nothing", None);
        }
        let key = form.get_field("request_key").unwrap_or_default();
        let mut events = Vec::new();
        for type_id in &picked {
            let Some(t) = self.cat.activity_type(type_id).filter(|t| t.weekly && !t.retired) else {
                return not_found();
            };
            let value = form.get_field(&format!("value_{type_id}")).unwrap_or_default();
            // One request key per entry, derived from the form's key, so a double tap logs once.
            let entry_key = (!key.is_empty()).then(|| format!("{key}:{type_id}"));
            match self.submission(&self.me, t, &value, Some(self.today), entry_key, "") {
                Ok(event) => events.push(event),
                Err(why) => return message(400, "Please check that", &format!("{}: {why}", t.label)),
            }
        }
        for event in &events {
            self.store.append(event, 0).await?;
        }
        redirect(&with_flash("/", "checkin"), None)
    }

    /// Up to three one-tap buttons on the member's own journey: the activities they log most
    /// that need no detail.
    fn quick_logs(&self, items: &[Item]) -> Vec<QuickLog> {
        let mut candidates: Vec<(&ActivityType, usize, usize)> = self
            .cat
            .activity_types
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.retired && t.weekly && t.field.is_none())
            .map(|(order, t)| (t, items.iter().filter(|i| i.activity_type == t.id).count(), order))
            .collect();
        candidates.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
        candidates
            .into_iter()
            .take(3)
            .map(|(t, _, _)| QuickLog {
                type_id: t.id.clone(),
                label: t.short_label.clone().unwrap_or_else(|| t.label.clone()),
                value: String::new(),
                request_key: uuid::Uuid::new_v4().to_string(),
            })
            .collect()
    }

    async fn item_action(&self, item_id: &str, action: &str, note: Option<String>, back: &str) -> Result<Response> {
        let events = self.store.events_for_item(item_id).await?;
        let Some(item) = replay(&events).into_iter().next() else {
            return not_found();
        };
        // "Delete" means withdraw while it waits, void once it counts; the log keeps both.
        let deleting = action == "delete";
        let action = match (action, item.state.is_waiting()) {
            ("delete", true) => "withdraw",
            ("delete", false) => "void",
            (other, _) => other,
        };
        let (action, kind) = match action {
            "confirm" => (Action::Confirm, EventKind::Confirmed),
            "chat" => (Action::Chat, EventKind::ChatRequested),
            "withdraw" => (Action::Withdraw, EventKind::Withdrawn),
            "void" => (Action::Void, EventKind::Voided),
            _ => return not_found(),
        };
        if !self.can(action, &item.subject_id, Some(&item)) {
            return not_found();
        }
        let note = match kind {
            EventKind::ChatRequested => Some(note.unwrap_or_else(|| "Let’s chat about this one at CG.".into())),
            EventKind::Voided if deleting => Some("Deleted".into()),
            EventKind::Voided => Some(note.unwrap_or_else(|| "Logged by mistake".into())),
            _ => None,
        };
        let appended = self
            .store
            .append(&self.follow_up(&item, kind, note), events.len())
            .await?;
        let flash = match (appended, kind) {
            (Appended::Conflict, _) => "changed",
            _ if deleting => "deleted",
            (_, EventKind::Confirmed) => "confirmed",
            (_, EventKind::ChatRequested) => "chat",
            (_, EventKind::Withdrawn) => "withdrawn",
            _ => "voided",
        };
        let back = if back.starts_with('/') && !back.starts_with("//") {
            back
        } else {
            "/"
        };
        redirect(&with_flash(back, flash), None)
    }

    async fn confirm_all(&self, subject_id: &str) -> Result<Response> {
        if !self.scope.leads.iter().any(|m| m == subject_id) {
            return not_found();
        }
        let events = self.store.events_for(&[subject_id]).await?;
        let items = replay(&events);
        let mut changed = false;
        for item in confirm_all_candidates(&items, subject_id) {
            if !self.can(Action::Confirm, subject_id, Some(item)) {
                continue;
            }
            let count = events.iter().filter(|e| e.item_id == item.id).count();
            changed |= self
                .store
                .append(&self.follow_up(item, EventKind::Confirmed, None), count)
                .await?
                == Appended::Conflict;
        }
        redirect(
            &with_flash("/", if changed { "changed" } else { "confirmed-all" }),
            None,
        )
    }

    fn follow_up(&self, item: &Item, kind: EventKind, note: Option<String>) -> Event {
        Event {
            id: uuid::Uuid::new_v4().to_string(),
            item_id: item.id.clone(),
            kind,
            subject_id: item.subject_id.clone(),
            actor_id: self.me.id.clone(),
            source: if self.me.role() == Role::Cgl {
                Source::Cgl
            } else {
                Source::Member
            },
            activity_type: None,
            value: None,
            occurred_on: None,
            recorded_at: self.now,
            requires_confirmation: false,
            note,
            request_key: None,
        }
    }

    fn local_date(&self, t: OffsetDateTime) -> Date {
        t.to_offset(self.offset).date()
    }
}

// ---------------------------------------------------------------- responses

fn html(page: impl Template) -> Result<Response> {
    let body = page.render().map_err(|e| worker::Error::RustError(e.to_string()))?;
    Response::from_html(body)
}

fn message(status: u16, heading: &str, body: &str) -> Result<Response> {
    let chrome = Chrome {
        title: heading.into(),
        viewer_name: String::new(),
        dev_picker: false,
        flash: None,
        tabs: Vec::new(),
    };
    Ok(html(MessagePage {
        chrome,
        heading: heading.into(),
        body: body.into(),
    })?
    .with_status(status))
}

fn not_found() -> Result<Response> {
    message(404, "Not found", "There's nothing here, or it isn't yours to see.")
}

fn redirect(location: &str, set_cookie: Option<&str>) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Location", location)?;
    if let Some(cookie) = set_cookie {
        headers.set("Set-Cookie", cookie)?;
    }
    Ok(Response::empty()?.with_status(303).with_headers(headers))
}

fn with_flash(path: &str, code: &str) -> String {
    let sep = if path.contains('?') { '&' } else { '?' };
    format!("{path}{sep}m={code}")
}

async fn dev_picker(store: &Store) -> Result<Response> {
    let people = store.people().await?.into_iter().map(|p| {
        let role = if p.role() == Role::Cgl { "CGL" } else { "member" }.to_string();
        (format!("/dev/as/{}", p.id), p.name, role)
    });
    let chrome = Chrome {
        title: "Choose a person".into(),
        viewer_name: String::new(),
        dev_picker: false,
        flash: None,
        tabs: Vec::new(),
    };
    html(DevPickPage {
        chrome,
        people: people.collect(),
    })
}

// ---------------------------------------------------------------- installable app

const MANIFEST: &str = include_str!("../static/manifest.webmanifest");
const ICON_192: &[u8] = include_bytes!("../static/icon-192.png");
const ICON_512: &[u8] = include_bytes!("../static/icon-512.png");
const ICON_MASKABLE: &[u8] = include_bytes!("../static/icon-maskable-512.png");
const APPLE_TOUCH: &[u8] = include_bytes!("../static/apple-touch-icon.png");

/// The web app manifest and icons, so the app can be added to a phone's home screen.
fn app_assets(req: &Request) -> Result<Option<Response>> {
    if req.method() != Method::Get {
        return Ok(None);
    }
    let (body, kind): (&[u8], &str) = match req.path().as_str() {
        "/manifest.webmanifest" => (MANIFEST.as_bytes(), "application/manifest+json"),
        "/icons/icon-192.png" => (ICON_192, "image/png"),
        "/icons/icon-512.png" => (ICON_512, "image/png"),
        "/icons/icon-maskable-512.png" => (ICON_MASKABLE, "image/png"),
        "/icons/apple-touch-icon.png" | "/apple-touch-icon.png" => (APPLE_TOUCH, "image/png"),
        _ => return Ok(None),
    };
    let headers = Headers::new();
    headers.set("Content-Type", kind)?;
    headers.set("Cache-Control", "public, max-age=86400")?;
    Ok(Some(Response::from_bytes(body.to_vec())?.with_headers(headers)))
}
