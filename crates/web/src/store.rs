//! The only module that talks to D1.

use journey_core::{Event, EventKind, GoalEvent, GoalEventKind, Horizon, Role, Source};
use serde::Deserialize;
use time::{Date, OffsetDateTime};
use worker::wasm_bindgen::JsValue;
use worker::{D1Database, Result};

pub struct Store {
    db: D1Database,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub role: String,
}

impl Person {
    pub fn role(&self) -> Role {
        if self.role == "cgl" { Role::Cgl } else { Role::Member }
    }

    pub fn first_name(&self) -> &str {
        self.name.split_whitespace().next().unwrap_or(&self.name)
    }
}

/// What happened to a conditional append.
#[derive(Debug, PartialEq, Eq)]
pub enum Appended {
    Inserted,
    /// The same form was submitted twice (same request key): already stored.
    Duplicate,
    /// Someone else changed the item first.
    Conflict,
}

#[derive(Deserialize)]
struct EventRow {
    id: String,
    item_id: String,
    kind: String,
    subject_id: String,
    actor_id: String,
    source: String,
    activity_type: Option<String>,
    value: Option<String>,
    occurred_on: Option<String>,
    recorded_at: f64,
    requires_confirmation: f64,
    note: Option<String>,
    request_key: Option<String>,
}

const EVENT_COLUMNS: &str = "id, item_id, kind, subject_id, actor_id, source, activity_type, value, occurred_on, \
     recorded_at, requires_confirmation, note, request_key";

impl Store {
    pub fn new(db: D1Database) -> Self {
        Store { db }
    }

    pub async fn person(&self, id: &str) -> Result<Option<Person>> {
        self.db
            .prepare("SELECT id, name, role FROM people WHERE id = ?1")
            .bind(&[id.into()])?
            .first(None)
            .await
    }

    pub async fn people(&self) -> Result<Vec<Person>> {
        self.db
            .prepare("SELECT id, name, role FROM people ORDER BY name")
            .all()
            .await?
            .results()
    }

    /// Members of the CGs `cgl_id` leads on `today`, sorted by name.
    pub async fn led_members(&self, cgl_id: &str, today: Date) -> Result<Vec<Person>> {
        self.db
            .prepare(
                "SELECT DISTINCT p.id, p.name, p.role
                   FROM cg_memberships l
                   JOIN cg_memberships m ON m.cg_id = l.cg_id AND m.kind = 'member'
                   JOIN people p ON p.id = m.person_id
                  WHERE l.person_id = ?1 AND l.kind = 'cgl'
                    AND l.from_date <= ?2 AND (l.to_date IS NULL OR l.to_date >= ?2)
                    AND m.from_date <= ?2 AND (m.to_date IS NULL OR m.to_date >= ?2)
                    AND p.id <> ?1
                  ORDER BY p.name",
            )
            .bind(&[cgl_id.into(), today.to_string().into()])?
            .all()
            .await?
            .results()
    }

    /// Everyone who is a member of `member_id`'s current CG(s) today, including
    /// `member_id`, sorted by name. Used only to work out the shared focus (design 007).
    pub async fn cg_mates(&self, member_id: &str, today: Date) -> Result<Vec<Person>> {
        self.db
            .prepare(
                "SELECT DISTINCT p.id, p.name, p.role
                   FROM cg_memberships me
                   JOIN cg_memberships m ON m.cg_id = me.cg_id AND m.kind = 'member'
                   JOIN people p ON p.id = m.person_id
                  WHERE me.person_id = ?1 AND me.kind = 'member'
                    AND me.from_date <= ?2 AND (me.to_date IS NULL OR me.to_date >= ?2)
                    AND m.from_date <= ?2 AND (m.to_date IS NULL OR m.to_date >= ?2)
                  ORDER BY p.name",
            )
            .bind(&[member_id.into(), today.to_string().into()])?
            .all()
            .await?
            .results()
    }

    /// The CGL of `member_id`'s current CG, if any.
    pub async fn cgl_of(&self, member_id: &str, today: Date) -> Result<Option<Person>> {
        self.db
            .prepare(
                "SELECT p.id, p.name, p.role
                   FROM cg_memberships m
                   JOIN cg_memberships l ON l.cg_id = m.cg_id AND l.kind = 'cgl'
                   JOIN people p ON p.id = l.person_id
                  WHERE m.person_id = ?1 AND m.kind = 'member'
                    AND m.from_date <= ?2 AND (m.to_date IS NULL OR m.to_date >= ?2)
                    AND l.from_date <= ?2 AND (l.to_date IS NULL OR l.to_date >= ?2)
                  LIMIT 1",
            )
            .bind(&[member_id.into(), today.to_string().into()])?
            .first(None)
            .await
    }

    /// The day `member_id` first joined a CG (design 006). `None` if never a member.
    pub async fn joined_on(&self, member_id: &str) -> Result<Option<Date>> {
        #[derive(Deserialize)]
        struct Row {
            joined: Option<String>,
        }
        let row: Option<Row> = self
            .db
            .prepare("SELECT MIN(from_date) AS joined FROM cg_memberships WHERE person_id = ?1 AND kind = 'member'")
            .bind(&[member_id.into()])?
            .first(None)
            .await?;
        Ok(row.and_then(|r| r.joined).as_deref().and_then(parse_date))
    }

    /// `joined_on` for several members in one query: (member id, first join day).
    pub async fn joined_on_many(&self, member_ids: &[&str]) -> Result<Vec<(String, Date)>> {
        if member_ids.is_empty() {
            return Ok(Vec::new());
        }
        #[derive(Deserialize)]
        struct Row {
            person_id: String,
            joined: String,
        }
        let marks = (1..=member_ids.len())
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT person_id, MIN(from_date) AS joined FROM cg_memberships
              WHERE kind = 'member' AND person_id IN ({marks}) GROUP BY person_id"
        );
        let args: Vec<JsValue> = member_ids.iter().map(|s| (*s).into()).collect();
        let rows: Vec<Row> = self.db.prepare(sql).bind(&args)?.all().await?.results()?;
        Ok(rows
            .into_iter()
            .filter_map(|r| Some((r.person_id, parse_date(&r.joined)?)))
            .collect())
    }

    /// Design 011: marks a reflection as shared with the member's CG. Append-only.
    pub async fn share_reflection(&self, item_id: &str, subject_id: &str, at: OffsetDateTime) -> Result<()> {
        self.db
            .prepare(
                "INSERT INTO reflection_shares (item_id, subject_id, recorded_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT (item_id) DO NOTHING",
            )
            .bind(&[
                item_id.into(),
                subject_id.into(),
                JsValue::from((at.unix_timestamp_nanos() / 1_000_000) as f64),
            ])?
            .run()
            .await?;
        Ok(())
    }

    /// Design 011: item ids of the shared reflections of these members.
    pub async fn shared_items(&self, subject_ids: &[&str]) -> Result<std::collections::HashSet<String>> {
        if subject_ids.is_empty() {
            return Ok(Default::default());
        }
        #[derive(Deserialize)]
        struct Row {
            item_id: String,
        }
        let marks = (1..=subject_ids.len())
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!("SELECT item_id FROM reflection_shares WHERE subject_id IN ({marks})");
        let args: Vec<JsValue> = subject_ids.iter().map(|s| (*s).into()).collect();
        let rows: Vec<Row> = self.db.prepare(sql).bind(&args)?.all().await?.results()?;
        Ok(rows.into_iter().map(|r| r.item_id).collect())
    }

    /// Design 012: one member's goal events, in recorded order.
    pub async fn goal_events(&self, member_id: &str) -> Result<Vec<GoalEvent>> {
        #[derive(Deserialize)]
        struct Row {
            id: String,
            goal_id: String,
            member_id: String,
            kind: String,
            horizon: Option<String>,
            period: Option<String>,
            text: Option<String>,
            area: Option<String>,
            recorded_at: f64,
        }
        let rows: Vec<Row> = self
            .db
            .prepare(
                "SELECT id, goal_id, member_id, kind, horizon, period, text, area, recorded_at
                   FROM goal_events WHERE member_id = ?1 ORDER BY seq",
            )
            .bind(&[member_id.into()])?
            .all()
            .await?
            .results()?;
        Ok(rows
            .into_iter()
            .filter_map(|r| {
                Some(GoalEvent {
                    id: r.id,
                    goal_id: r.goal_id,
                    member_id: r.member_id,
                    kind: match r.kind.as_str() {
                        "set" => GoalEventKind::Set,
                        "done" => GoalEventKind::Done,
                        "let_go" => GoalEventKind::LetGo,
                        _ => return None,
                    },
                    horizon: match r.horizon.as_deref() {
                        Some("month") => Some(Horizon::Month),
                        Some("year") => Some(Horizon::Year),
                        _ => None,
                    },
                    period: r.period,
                    text: r.text,
                    area: r.area,
                    recorded_at: OffsetDateTime::from_unix_timestamp_nanos(r.recorded_at as i128 * 1_000_000).ok()?,
                })
            })
            .collect())
    }

    /// Design 012: appends one goal event.
    pub async fn append_goal_event(&self, e: &GoalEvent) -> Result<()> {
        let opt = |v: &Option<String>| v.as_deref().map_or(JsValue::NULL, JsValue::from);
        let kind = match e.kind {
            GoalEventKind::Set => "set",
            GoalEventKind::Done => "done",
            GoalEventKind::LetGo => "let_go",
        };
        let horizon = match e.horizon {
            Some(Horizon::Month) => JsValue::from("month"),
            Some(Horizon::Year) => JsValue::from("year"),
            None => JsValue::NULL,
        };
        self.db
            .prepare(
                "INSERT INTO goal_events (id, goal_id, member_id, kind, horizon, period, text, area, recorded_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )
            .bind(&[
                e.id.as_str().into(),
                e.goal_id.as_str().into(),
                e.member_id.as_str().into(),
                kind.into(),
                horizon,
                opt(&e.period),
                opt(&e.text),
                opt(&e.area),
                JsValue::from((e.recorded_at.unix_timestamp_nanos() / 1_000_000) as f64),
            ])?
            .run()
            .await?;
        Ok(())
    }

    /// Every event for these members, in recorded order.
    pub async fn events_for(&self, subject_ids: &[&str]) -> Result<Vec<Event>> {
        if subject_ids.is_empty() {
            return Ok(Vec::new());
        }
        let marks = (1..=subject_ids.len())
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!("SELECT {EVENT_COLUMNS} FROM events WHERE subject_id IN ({marks}) ORDER BY seq");
        let args: Vec<JsValue> = subject_ids.iter().map(|s| (*s).into()).collect();
        let rows: Vec<EventRow> = self.db.prepare(sql).bind(&args)?.all().await?.results()?;
        Ok(rows.into_iter().filter_map(to_event).collect())
    }

    /// Every event for one item, in recorded order.
    pub async fn events_for_item(&self, item_id: &str) -> Result<Vec<Event>> {
        let sql = format!("SELECT {EVENT_COLUMNS} FROM events WHERE item_id = ?1 ORDER BY seq");
        let rows: Vec<EventRow> = self.db.prepare(sql).bind(&[item_id.into()])?.all().await?.results()?;
        Ok(rows.into_iter().filter_map(to_event).collect())
    }

    /// Appends `event` only if its item still has exactly `expected_count` events.
    /// D1 has no interactive transactions, so the check and the insert are one statement.
    pub async fn append(&self, event: &Event, expected_count: usize) -> Result<Appended> {
        let sql = format!(
            "INSERT INTO events ({EVENT_COLUMNS})
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13
              WHERE (SELECT COUNT(*) FROM events WHERE item_id = ?2) = ?14
             ON CONFLICT (request_key) DO NOTHING"
        );
        let opt = |v: &Option<String>| v.as_deref().map_or(JsValue::NULL, JsValue::from);
        let args = [
            event.id.as_str().into(),
            event.item_id.as_str().into(),
            kind_str(event.kind).into(),
            event.subject_id.as_str().into(),
            event.actor_id.as_str().into(),
            source_str(event.source).into(),
            opt(&event.activity_type),
            opt(&event.value),
            event.occurred_on.map_or(JsValue::NULL, |d| d.to_string().into()),
            JsValue::from((event.recorded_at.unix_timestamp_nanos() / 1_000_000) as f64),
            JsValue::from(if event.requires_confirmation { 1 } else { 0 }),
            opt(&event.note),
            opt(&event.request_key),
            JsValue::from(expected_count as f64),
        ];
        let result = self.db.prepare(sql).bind(&args)?.run().await?;
        let changes = result.meta()?.and_then(|m| m.changes).unwrap_or(0);
        if changes > 0 {
            return Ok(Appended::Inserted);
        }
        if let Some(key) = &event.request_key {
            let seen: Option<f64> = self
                .db
                .prepare("SELECT 1 AS seen FROM events WHERE request_key = ?1")
                .bind(&[key.as_str().into()])?
                .first(Some("seen"))
                .await?;
            if seen.is_some() {
                return Ok(Appended::Duplicate);
            }
        }
        Ok(Appended::Conflict)
    }
}

fn to_event(r: EventRow) -> Option<Event> {
    Some(Event {
        id: r.id,
        item_id: r.item_id,
        kind: parse_kind(&r.kind)?,
        subject_id: r.subject_id,
        actor_id: r.actor_id,
        source: parse_source(&r.source)?,
        activity_type: r.activity_type,
        value: r.value,
        occurred_on: r.occurred_on.as_deref().and_then(parse_date),
        recorded_at: OffsetDateTime::from_unix_timestamp_nanos(r.recorded_at as i128 * 1_000_000).ok()?,
        requires_confirmation: r.requires_confirmation != 0.0,
        note: r.note,
        request_key: r.request_key,
    })
}

pub fn parse_date(text: &str) -> Option<Date> {
    Date::parse(text, time::macros::format_description!("[year]-[month]-[day]")).ok()
}

fn kind_str(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Submitted => "submitted",
        EventKind::Confirmed => "confirmed",
        EventKind::ChatRequested => "chat_requested",
        EventKind::Withdrawn => "withdrawn",
        EventKind::Voided => "voided",
    }
}

fn parse_kind(text: &str) -> Option<EventKind> {
    Some(match text {
        "submitted" => EventKind::Submitted,
        "confirmed" => EventKind::Confirmed,
        "chat_requested" => EventKind::ChatRequested,
        "withdrawn" => EventKind::Withdrawn,
        "voided" => EventKind::Voided,
        _ => return None,
    })
}

fn source_str(source: Source) -> &'static str {
    match source {
        Source::Member => "member",
        Source::Cgl => "cgl",
        Source::Import => "import",
        Source::Admin => "admin",
    }
}

fn parse_source(text: &str) -> Option<Source> {
    Some(match text {
        "member" => Source::Member,
        "cgl" => Source::Cgl,
        "import" => Source::Import,
        "admin" => Source::Admin,
        _ => return None,
    })
}
