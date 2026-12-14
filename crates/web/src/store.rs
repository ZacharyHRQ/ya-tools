//! The only module that talks to D1.

use journey_core::{Event, EventKind, GoalEvent, GoalEventKind, Horizon, Role, Source};
use serde::Deserialize;
use time::{Date, Duration, OffsetDateTime};
use worker::wasm_bindgen::JsValue;
use worker::{D1Database, Result};

pub struct Store {
    db: D1Database,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub email: Option<String>,
    pub role: String,
    pub active: f64,
    pub is_super_admin: f64,
    pub seen_guide_at: Option<f64>,
}

impl Person {
    pub fn role(&self) -> Role {
        if self.is_super_admin != 0.0 {
            Role::SuperAdmin
        } else if self.role == "cgl" {
            Role::Cgl
        } else {
            Role::Member
        }
    }

    pub fn role_str(&self) -> &'static str {
        if self.is_super_admin != 0.0 {
            "super_admin"
        } else if self.role == "cgl" {
            "cgl"
        } else {
            "member"
        }
    }

    pub fn is_active(&self) -> bool {
        self.active != 0.0
    }

    pub fn first_name(&self) -> &str {
        self.name.split_whitespace().next().unwrap_or(&self.name)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Cg {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UatFeedback {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub page_path: Option<String>,
    pub reporter_id: Option<String>,
    pub reporter_role: Option<String>,
    pub status: String,
    pub created_at: f64,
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

const PERSON_COLUMNS: &str = "id, name, email, role, active, is_super_admin, seen_guide_at";
const P_COLUMNS: &str = "p.id, p.name, p.email, p.role, p.active, p.is_super_admin, p.seen_guide_at";
const EVENT_COLUMNS: &str = "id, item_id, kind, subject_id, actor_id, source, activity_type, value, occurred_on, \
     recorded_at, requires_confirmation, note, request_key";

impl Store {
    pub fn new(db: D1Database) -> Self {
        Store { db }
    }

    pub async fn ping(&self) -> Result<()> {
        let _: Option<f64> = self.db.prepare("SELECT 1 AS ok").first(Some("ok")).await?;
        Ok(())
    }

    pub async fn person(&self, id: &str) -> Result<Option<Person>> {
        let sql = format!("SELECT {PERSON_COLUMNS} FROM people WHERE id = ?1");
        self.db.prepare(sql).bind(&[id.into()])?.first(None).await
    }

    pub async fn person_by_email(&self, email_lower: &str) -> Result<Option<Person>> {
        let sql = format!("SELECT {PERSON_COLUMNS} FROM people WHERE LOWER(email) = ?1 AND active = 1");
        self.db.prepare(sql).bind(&[email_lower.into()])?.first(None).await
    }

    pub async fn people(&self) -> Result<Vec<Person>> {
        let sql = format!("SELECT {PERSON_COLUMNS} FROM people ORDER BY name");
        self.db.prepare(sql).all().await?.results()
    }

    pub async fn active_people(&self) -> Result<Vec<Person>> {
        let sql = format!("SELECT {PERSON_COLUMNS} FROM people WHERE active = 1 ORDER BY name");
        self.db.prepare(sql).all().await?.results()
    }

    pub async fn all_people(&self) -> Result<Vec<Person>> {
        let sql = format!("SELECT {PERSON_COLUMNS} FROM people ORDER BY active DESC, name ASC");
        self.db.prepare(sql).all().await?.results()
    }

    pub async fn super_admin_person(&self) -> Result<Option<Person>> {
        let sql = format!(
            "SELECT {PERSON_COLUMNS} FROM people WHERE is_super_admin = 1 AND active = 1 ORDER BY name LIMIT 1"
        );
        self.db.prepare(sql).first(None).await
    }

    pub async fn count_active_super_admins(&self) -> Result<usize> {
        let count: Option<f64> = self
            .db
            .prepare("SELECT COUNT(*) AS cnt FROM people WHERE is_super_admin = 1 AND active = 1")
            .first(Some("cnt"))
            .await?;
        Ok(count.unwrap_or(0.0) as usize)
    }

    /// Active members of the CGs `cgl_id` leads on `today`, sorted by name.
    pub async fn led_members(&self, cgl_id: &str, today: Date) -> Result<Vec<Person>> {
        let sql = format!(
            "SELECT DISTINCT {P_COLUMNS}
               FROM cg_memberships l
               JOIN cg_memberships m ON m.cg_id = l.cg_id AND m.kind = 'member'
               JOIN people p ON p.id = m.person_id
              WHERE l.person_id = ?1 AND l.kind = 'cgl'
                AND l.from_date <= ?2 AND (l.to_date IS NULL OR l.to_date >= ?2)
                AND m.from_date <= ?2 AND (m.to_date IS NULL OR m.to_date >= ?2)
                AND p.active = 1
                AND p.id <> ?1
              ORDER BY p.name"
        );
        self.db
            .prepare(sql)
            .bind(&[cgl_id.into(), today.to_string().into()])?
            .all()
            .await?
            .results()
    }

    /// Everyone active who is a member of `member_id`'s current CG(s) today, including
    /// `member_id`, sorted by name. Used only to work out the shared focus (design 007).
    pub async fn cg_mates(&self, member_id: &str, today: Date) -> Result<Vec<Person>> {
        let sql = format!(
            "SELECT DISTINCT {P_COLUMNS}
               FROM cg_memberships me
               JOIN cg_memberships m ON m.cg_id = me.cg_id AND m.kind = 'member'
               JOIN people p ON p.id = m.person_id
              WHERE me.person_id = ?1 AND me.kind = 'member'
                AND me.from_date <= ?2 AND (me.to_date IS NULL OR me.to_date >= ?2)
                AND m.from_date <= ?2 AND (m.to_date IS NULL OR m.to_date >= ?2)
                AND p.active = 1
              ORDER BY p.name"
        );
        self.db
            .prepare(sql)
            .bind(&[member_id.into(), today.to_string().into()])?
            .all()
            .await?
            .results()
    }

    /// The active CGL of `member_id`'s current CG, if any.
    pub async fn cgl_of(&self, member_id: &str, today: Date) -> Result<Option<Person>> {
        let sql = format!(
            "SELECT {P_COLUMNS}
               FROM cg_memberships m
               JOIN cg_memberships l ON l.cg_id = m.cg_id AND l.kind = 'cgl'
               JOIN people p ON p.id = l.person_id
              WHERE m.person_id = ?1 AND m.kind = 'member'
                AND m.from_date <= ?2 AND (m.to_date IS NULL OR m.to_date >= ?2)
                AND l.from_date <= ?2 AND (l.to_date IS NULL OR l.to_date >= ?2)
                AND p.active = 1
              LIMIT 1"
        );
        self.db
            .prepare(sql)
            .bind(&[member_id.into(), today.to_string().into()])?
            .first(None)
            .await
    }

    /// All CGs sorted alphabetically by name.
    pub async fn cgs(&self) -> Result<Vec<Cg>> {
        self.db
            .prepare("SELECT id, name FROM cgs ORDER BY name")
            .all()
            .await?
            .results()
    }

    pub async fn cg(&self, cg_id: &str) -> Result<Option<Cg>> {
        self.db
            .prepare("SELECT id, name FROM cgs WHERE id = ?1")
            .bind(&[cg_id.into()])?
            .first(None)
            .await
    }

    /// Active members of `cg_id` today, sorted by name.
    pub async fn cg_members(&self, cg_id: &str, today: Date) -> Result<Vec<Person>> {
        let sql = format!(
            "SELECT DISTINCT {P_COLUMNS}
               FROM cg_memberships m
               JOIN people p ON p.id = m.person_id
              WHERE m.cg_id = ?1 AND m.kind = 'member'
                AND m.from_date <= ?2 AND (m.to_date IS NULL OR m.to_date >= ?2)
                AND p.active = 1
              ORDER BY p.name"
        );
        self.db
            .prepare(sql)
            .bind(&[cg_id.into(), today.to_string().into()])?
            .all()
            .await?
            .results()
    }

    /// Active CGLs of `cg_id` today, sorted by name.
    pub async fn cg_leaders(&self, cg_id: &str, today: Date) -> Result<Vec<Person>> {
        let sql = format!(
            "SELECT DISTINCT {P_COLUMNS}
               FROM cg_memberships l
               JOIN people p ON p.id = l.person_id
              WHERE l.cg_id = ?1 AND l.kind = 'cgl'
                AND l.from_date <= ?2 AND (l.to_date IS NULL OR l.to_date >= ?2)
                AND p.active = 1
              ORDER BY p.name"
        );
        self.db
            .prepare(sql)
            .bind(&[cg_id.into(), today.to_string().into()])?
            .all()
            .await?
            .results()
    }

    /// CGs led by `cgl_id` today, sorted by name.
    pub async fn cgs_led_by(&self, cgl_id: &str, today: Date) -> Result<Vec<Cg>> {
        self.db
            .prepare(
                "SELECT DISTINCT c.id, c.name
                   FROM cg_memberships l
                   JOIN cgs c ON c.id = l.cg_id
                  WHERE l.person_id = ?1 AND l.kind = 'cgl'
                    AND l.from_date <= ?2 AND (l.to_date IS NULL OR l.to_date >= ?2)
                  ORDER BY c.name",
            )
            .bind(&[cgl_id.into(), today.to_string().into()])?
            .all()
            .await?
            .results()
    }

    /// Current memberships `(person_id, cg_id, kind)` on `today`.
    pub async fn current_memberships(&self, today: Date) -> Result<Vec<(String, String, String)>> {
        #[derive(Deserialize)]
        struct Row {
            person_id: String,
            cg_id: String,
            kind: String,
        }
        let rows: Vec<Row> = self
            .db
            .prepare(
                "SELECT person_id, cg_id, kind
                   FROM cg_memberships
                  WHERE from_date <= ?1 AND (to_date IS NULL OR to_date >= ?1)",
            )
            .bind(&[today.to_string().into()])?
            .all()
            .await?
            .results()?;
        Ok(rows.into_iter().map(|r| (r.person_id, r.cg_id, r.kind)).collect())
    }

    // ------------------------------------------------------------ auth & sessions

    pub async fn count_recent_login_requests(&self, key_hash: &str, since_ms: i64) -> Result<usize> {
        let count: Option<f64> = self
            .db
            .prepare("SELECT COUNT(*) AS cnt FROM login_requests WHERE key_hash = ?1 AND created_at >= ?2")
            .bind(&[key_hash.into(), JsValue::from(since_ms as f64)])?
            .first(Some("cnt"))
            .await?;
        Ok(count.unwrap_or(0.0) as usize)
    }

    pub async fn record_login_request(&self, key_hash: &str, now_ms: i64) -> Result<()> {
        self.db
            .prepare("INSERT INTO login_requests (key_hash, created_at) VALUES (?1, ?2)")
            .bind(&[key_hash.into(), JsValue::from(now_ms as f64)])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn create_magic_link(
        &self,
        token_hash: &str,
        person_id: &str,
        email: &str,
        now_ms: i64,
        expires_ms: i64,
        ip: Option<&str>,
    ) -> Result<()> {
        let ip_val = ip.map_or(JsValue::NULL, JsValue::from);
        self.db
            .prepare(
                "INSERT INTO magic_links (token_hash, person_id, email, created_at, expires_at, request_ip)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .bind(&[
                token_hash.into(),
                person_id.into(),
                email.into(),
                JsValue::from(now_ms as f64),
                JsValue::from(expires_ms as f64),
                ip_val,
            ])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn peek_valid_magic_link(&self, token_hash: &str, now_ms: i64) -> Result<Option<Person>> {
        let sql = format!(
            "SELECT {P_COLUMNS}
               FROM magic_links m
               JOIN people p ON p.id = m.person_id
              WHERE m.token_hash = ?1
                AND m.used_at IS NULL
                AND m.expires_at >= ?2
                AND p.active = 1"
        );
        self.db
            .prepare(sql)
            .bind(&[token_hash.into(), JsValue::from(now_ms as f64)])?
            .first(None)
            .await
    }

    pub async fn consume_magic_link(&self, token_hash: &str, now_ms: i64) -> Result<Option<Person>> {
        let res = self
            .db
            .prepare(
                "UPDATE magic_links
                    SET used_at = ?1
                  WHERE token_hash = ?2
                    AND used_at IS NULL
                    AND expires_at >= ?1
                    AND EXISTS (SELECT 1 FROM people p WHERE p.id = magic_links.person_id AND p.active = 1)",
            )
            .bind(&[JsValue::from(now_ms as f64), token_hash.into()])?
            .run()
            .await?;
        let changes = res.meta()?.and_then(|m| m.changes).unwrap_or(0);
        if changes == 0 {
            return Ok(None);
        }
        let sql = format!(
            "SELECT {P_COLUMNS}
               FROM magic_links m
               JOIN people p ON p.id = m.person_id
              WHERE m.token_hash = ?1 AND p.active = 1"
        );
        self.db.prepare(sql).bind(&[token_hash.into()])?.first(None).await
    }

    pub async fn create_session(&self, token_hash: &str, person_id: &str, now_ms: i64, expires_ms: i64) -> Result<()> {
        self.db
            .prepare(
                "INSERT INTO sessions (token_hash, person_id, created_at, expires_at)
                 VALUES (?1, ?2, ?3, ?4)",
            )
            .bind(&[
                token_hash.into(),
                person_id.into(),
                JsValue::from(now_ms as f64),
                JsValue::from(expires_ms as f64),
            ])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn session_person(&self, token_hash: &str, now_ms: i64) -> Result<Option<Person>> {
        let sql = format!(
            "SELECT {P_COLUMNS}
               FROM sessions s
               JOIN people p ON p.id = s.person_id
              WHERE s.token_hash = ?1
                AND s.revoked_at IS NULL
                AND s.expires_at >= ?2
                AND p.active = 1"
        );
        self.db
            .prepare(sql)
            .bind(&[token_hash.into(), JsValue::from(now_ms as f64)])?
            .first(None)
            .await
    }

    pub async fn revoke_session(&self, token_hash: &str, now_ms: i64) -> Result<()> {
        self.db
            .prepare("UPDATE sessions SET revoked_at = ?1 WHERE token_hash = ?2 AND revoked_at IS NULL")
            .bind(&[JsValue::from(now_ms as f64), token_hash.into()])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn revoke_all_sessions(&self, person_id: &str, now_ms: i64) -> Result<()> {
        self.db
            .prepare("UPDATE sessions SET revoked_at = ?1 WHERE person_id = ?2 AND revoked_at IS NULL")
            .bind(&[JsValue::from(now_ms as f64), person_id.into()])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn mark_seen_guide(&self, person_id: &str, now_ms: i64) -> Result<()> {
        self.db
            .prepare("UPDATE people SET seen_guide_at = COALESCE(seen_guide_at, ?1) WHERE id = ?2")
            .bind(&[JsValue::from(now_ms as f64), person_id.into()])?
            .run()
            .await?;
        Ok(())
    }

    // ------------------------------------------------------------ admin & CG management

    async fn audit(
        &self,
        actor_id: &str,
        action: &str,
        target_id: &str,
        detail: Option<&str>,
        now_ms: i64,
    ) -> Result<()> {
        let audit_id = uuid::Uuid::new_v4().to_string();
        self.db
            .prepare(
                "INSERT INTO admin_audit_log (id, actor_id, action, target_id, detail, recorded_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .bind(&[
                audit_id.into(),
                actor_id.into(),
                action.into(),
                target_id.into(),
                detail.map_or(JsValue::NULL, JsValue::from),
                JsValue::from(now_ms as f64),
            ])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn create_cg(&self, id: &str, name: &str, actor_id: &str, now_ms: i64) -> Result<()> {
        self.db
            .prepare("INSERT INTO cgs (id, name) VALUES (?1, ?2)")
            .bind(&[id.into(), name.into()])?
            .run()
            .await?;
        self.audit(actor_id, "create_cg", id, Some(name), now_ms).await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn create_person(
        &self,
        id: &str,
        name: &str,
        email: Option<&str>,
        role: &str,
        cg_id: Option<&str>,
        today: Date,
        actor_id: &str,
        now_ms: i64,
    ) -> Result<()> {
        let (db_role, is_super_admin) = match role {
            "super_admin" => ("cgl", 1),
            "cgl" => ("cgl", 0),
            _ => ("member", 0),
        };
        self.db
            .prepare(
                "INSERT INTO people (id, name, email, role, active, is_super_admin) VALUES (?1, ?2, ?3, ?4, 1, ?5)",
            )
            .bind(&[
                id.into(),
                name.into(),
                email.map_or(JsValue::NULL, JsValue::from),
                db_role.into(),
                JsValue::from(is_super_admin),
            ])?
            .run()
            .await?;
        if let Some(cg) = cg_id {
            let kind = if role == "cgl" { "cgl" } else { "member" };
            self.db
                .prepare("INSERT INTO cg_memberships (person_id, cg_id, kind, from_date) VALUES (?1, ?2, ?3, ?4)")
                .bind(&[id.into(), cg.into(), kind.into(), today.to_string().into()])?
                .run()
                .await?;
        }
        let detail = format!("role={role}; cg={}", cg_id.unwrap_or("none"));
        self.audit(actor_id, "create_person", id, Some(&detail), now_ms).await
    }

    pub async fn update_person(
        &self,
        id: &str,
        name: &str,
        email: Option<&str>,
        role: &str,
        actor_id: &str,
        now_ms: i64,
    ) -> Result<()> {
        let (db_role, is_super_admin) = match role {
            "super_admin" => ("cgl", 1),
            "cgl" => ("cgl", 0),
            _ => ("member", 0),
        };
        self.db
            .prepare("UPDATE people SET name = ?1, email = ?2, role = ?3, is_super_admin = ?4 WHERE id = ?5")
            .bind(&[
                name.into(),
                email.map_or(JsValue::NULL, JsValue::from),
                db_role.into(),
                JsValue::from(is_super_admin),
                id.into(),
            ])?
            .run()
            .await?;
        self.audit(actor_id, "update_person", id, Some(&format!("role={role}")), now_ms)
            .await
    }

    pub async fn assign_cg(
        &self,
        person_id: &str,
        cg_id: Option<&str>,
        kind: &str,
        today: Date,
        actor_id: &str,
        now_ms: i64,
    ) -> Result<()> {
        let yesterday = today - Duration::days(1);
        self.db
            .prepare(
                "UPDATE cg_memberships
                    SET to_date = ?1
                  WHERE person_id = ?2
                    AND (to_date IS NULL OR to_date >= ?3)",
            )
            .bind(&[yesterday.to_string().into(), person_id.into(), today.to_string().into()])?
            .run()
            .await?;
        if let Some(cg) = cg_id {
            self.db
                .prepare("INSERT INTO cg_memberships (person_id, cg_id, kind, from_date) VALUES (?1, ?2, ?3, ?4)")
                .bind(&[person_id.into(), cg.into(), kind.into(), today.to_string().into()])?
                .run()
                .await?;
        }
        let detail = format!("cg={}; kind={kind}", cg_id.unwrap_or("none"));
        self.audit(actor_id, "assign_cg", person_id, Some(&detail), now_ms)
            .await
    }

    pub async fn set_person_active(&self, person_id: &str, active: bool, actor_id: &str, now_ms: i64) -> Result<()> {
        self.db
            .prepare("UPDATE people SET active = ?1 WHERE id = ?2")
            .bind(&[JsValue::from(if active { 1 } else { 0 }), person_id.into()])?
            .run()
            .await?;
        if !active {
            self.revoke_all_sessions(person_id, now_ms).await?;
        }
        let action = if active { "activate_person" } else { "deactivate_person" };
        self.audit(actor_id, action, person_id, None, now_ms).await
    }

    // ------------------------------------------------------------ journey & events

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

    // ------------------------------------------------------------ UAT feedback

    #[allow(clippy::too_many_arguments)]
    pub async fn insert_uat_feedback(
        &self,
        id: &str,
        kind: &str,
        title: &str,
        detail: &str,
        page_path: Option<&str>,
        reporter_id: Option<&str>,
        reporter_role: Option<&str>,
        now_ms: i64,
    ) -> Result<()> {
        let opt = |v: Option<&str>| v.map_or(JsValue::NULL, JsValue::from);
        self.db
            .prepare(
                "INSERT INTO uat_feedback (id, kind, title, detail, page_path, reporter_id, reporter_role, status, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'open', ?8)",
            )
            .bind(&[
                id.into(),
                kind.into(),
                title.into(),
                detail.into(),
                opt(page_path),
                opt(reporter_id),
                opt(reporter_role),
                JsValue::from(now_ms as f64),
            ])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn list_uat_feedback(&self, limit: usize) -> Result<Vec<UatFeedback>> {
        self.db
            .prepare(
                "SELECT id, kind, title, detail, page_path, reporter_id, reporter_role, status, created_at
                   FROM uat_feedback
                  ORDER BY created_at DESC
                  LIMIT ?1",
            )
            .bind(&[JsValue::from(limit as f64)])?
            .all()
            .await?
            .results()
    }

    pub async fn update_uat_feedback_status(&self, id: &str, status: &str) -> Result<bool> {
        let res = self
            .db
            .prepare("UPDATE uat_feedback SET status = ?1 WHERE id = ?2")
            .bind(&[status.into(), id.into()])?
            .run()
            .await?;
        Ok(res.meta()?.and_then(|m| m.changes).unwrap_or(0) > 0)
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
