//! UAT testing hub: persona switcher, test account generator, magic-link
//! trigger, and feature-request / feedback capture. Strictly active only when
//! `UAT_TOOLS = "on"`.

use std::collections::HashMap;

use journey_core::{Event, EventKind, Role, Source, normalise_email, sha256_hex};
use time::{Duration, OffsetDateTime};
use worker::{Env, Headers, Method, Request, Response, Result, console_error};

use crate::store::{Person, Store};
use crate::views::{Chrome, UatFeedbackRow, UatMagicLinkResult, UatPage, UatPersonRow, fmt_date};
use crate::{actor, auth, html, message, slugify_id, with_flash};

fn short_hex() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..4].to_string()
}

fn role_label(role: Role) -> &'static str {
    match role {
        Role::SuperAdmin => "Zone Leader",
        Role::Cgl => "CGL",
        Role::Member => "Member",
    }
}

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "feature" => "Feature",
        "ux" => "UI / UX",
        "bug" => "Bug",
        _ => "Note",
    }
}

fn switch_cookies(headers: &Headers, person_id: &str) -> Result<()> {
    headers.append("Set-Cookie", &actor::clear_cookie(actor::SESSION_COOKIE))?;
    headers.append("Set-Cookie", &actor::set_cookie(person_id))?;
    headers.append("Set-Cookie", actor::SEEN_GUIDE_COOKIE)?;
    Ok(())
}

pub async fn dispatch(
    mut req: Request,
    env: &Env,
    store: &Store,
    segments: &[&str],
    query: &HashMap<String, String>,
    flash: Option<String>,
    now_ms: i64,
) -> Result<Response> {
    if !actor::uat_enabled(env) {
        return crate::not_found();
    }

    let current = crate::resolve_viewer(&req, env, store, now_ms).await?;
    let viewer = current.as_ref().map(|(p, _)| p);

    match (req.method(), segments) {
        (Method::Get, ["uat"]) => {
            let page_hint = query.get("from").map(|s| s.trim().to_string()).unwrap_or_default();
            render_hub(env, store, current.as_ref(), flash, page_hint, None).await
        }
        (Method::Post, ["uat", "switch", id]) => {
            let Some(person) = store.person(id).await? else {
                return crate::not_found();
            };
            if !person.is_active() {
                return crate::not_found();
            }
            let headers = Headers::new();
            headers.set("Location", &with_flash("/", "uat-switched"))?;
            switch_cookies(&headers, &person.id)?;
            Ok(Response::empty()?.with_status(303).with_headers(headers))
        }
        (Method::Post, ["uat", "accounts", "generate"]) => generate_account(&mut req, env, store, viewer, now_ms).await,
        (Method::Post, ["uat", "magic-link"]) => send_magic_link(&mut req, env, store, current.as_ref(), now_ms).await,
        (Method::Post, ["uat", "feedback"]) => submit_feedback(&mut req, store, viewer, now_ms).await,
        (Method::Post, ["uat", "feedback", id, "status"]) => update_feedback_status(&mut req, store, id).await,
        _ => crate::not_found(),
    }
}

async fn render_hub(
    env: &Env,
    store: &Store,
    current: Option<&(Person, bool)>,
    flash: Option<String>,
    page_hint: String,
    magic_link_result: Option<UatMagicLinkResult>,
) -> Result<Response> {
    let (_now, _now_ms, offset, today) = crate::church_clock(env)?;
    let (active_people, all_people, cgs, memberships, raw_feedback) = futures::join!(
        store.active_people(),
        store.all_people(),
        store.cgs(),
        store.current_memberships(today),
        store.list_uat_feedback(25)
    );
    let active_people = active_people?;
    let all_people = all_people?;
    let cgs = cgs?;
    let memberships = memberships?;
    let raw_feedback = raw_feedback?;

    let cg_names: HashMap<&str, &str> = cgs.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect();
    let person_names: HashMap<&str, &str> = all_people.iter().map(|p| (p.id.as_str(), p.name.as_str())).collect();

    let current_id = current.map(|(p, _)| p.id.as_str());
    let mut people: Vec<UatPersonRow> = active_people
        .iter()
        .map(|p| {
            let cg_name = memberships
                .iter()
                .find(|(pid, _, _)| pid == &p.id)
                .and_then(|(_, cg_id, _)| cg_names.get(cg_id.as_str()).copied())
                .unwrap_or(if p.role() == Role::SuperAdmin {
                    "Zone-wide"
                } else {
                    "Unassigned"
                })
                .to_string();
            UatPersonRow {
                id: p.id.clone(),
                name: p.name.clone(),
                email: p.email.clone().unwrap_or_default(),
                role: p.role_str().to_string(),
                role_label: role_label(p.role()).to_string(),
                cg_name,
                is_current: current_id == Some(p.id.as_str()),
            }
        })
        .collect();
    people.sort_by_key(|p| match p.role.as_str() {
        "super_admin" => (0, p.name.clone()),
        "cgl" => (1, p.name.clone()),
        _ => (2, p.name.clone()),
    });

    let feedback = raw_feedback
        .into_iter()
        .map(|f| {
            let when = OffsetDateTime::from_unix_timestamp_nanos(f.created_at as i128 * 1_000_000)
                .map(|t| fmt_date(t.to_offset(offset).date()))
                .unwrap_or_else(|_| "Recently".into());
            let reporter = f
                .reporter_id
                .as_deref()
                .and_then(|id| person_names.get(id).copied())
                .unwrap_or("UAT tester")
                .to_string();
            UatFeedbackRow {
                id: f.id,
                kind_label: kind_label(&f.kind).to_string(),
                title: f.title,
                detail: f.detail,
                page_path: f.page_path.unwrap_or_default(),
                reporter,
                status: f.status,
                when,
            }
        })
        .collect();

    let (current_name, current_role, signed_in_session, dev_picker) = match current {
        Some((p, via_session)) => (
            p.name.clone(),
            role_label(p.role()).to_string(),
            *via_session,
            actor::picker_enabled(env) && !*via_session,
        ),
        None => (String::new(), String::new(), false, false),
    };

    html(UatPage {
        chrome: Chrome {
            title: "UAT Hub".into(),
            viewer_name: current_name.clone(),
            dev_picker,
            signed_in_session,
            uat_enabled: true,
            flash,
            tabs: Vec::new(),
        },
        current_name,
        current_role,
        people,
        cg_options: cgs.into_iter().map(|c| (c.id, c.name)).collect(),
        feedback,
        page_hint,
        magic_link_result,
    })
}

async fn unique_uat_person_id(store: &Store, name: &str) -> Result<String> {
    let base = slugify_id(name, "uat-user");
    if store.person(&base).await?.is_none() {
        return Ok(base);
    }
    for _ in 0..8 {
        let cand = format!("{base}-{}", short_hex());
        if store.person(&cand).await?.is_none() {
            return Ok(cand);
        }
    }
    Ok(uuid::Uuid::new_v4().to_string())
}

async fn generate_account(
    req: &mut Request,
    env: &Env,
    store: &Store,
    viewer: Option<&Person>,
    now_ms: i64,
) -> Result<Response> {
    let form = req.form_data().await?;
    let role = match form.get_field("role").unwrap_or_default().as_str() {
        "cgl" => "cgl",
        "super_admin" => "super_admin",
        "" | "member" => "member",
        _ => return message(400, "Please check that", "Invalid role."),
    };
    let tag = short_hex();
    let raw_name = form.get_field("name").unwrap_or_default();
    let name = if raw_name.trim().is_empty() {
        match role {
            "super_admin" => format!("UAT Leader {tag}"),
            "cgl" => format!("UAT CGL {tag}"),
            _ => format!("UAT Member {tag}"),
        }
    } else {
        let trimmed = raw_name.trim().to_string();
        if trimmed.chars().count() > 100 {
            return message(400, "Please check that", "Name must be 100 characters or fewer.");
        }
        trimmed
    };

    let id = unique_uat_person_id(store, &name).await?;
    let raw_email = form.get_field("email").unwrap_or_default();
    let email = if raw_email.trim().is_empty() {
        format!("uat.{id}@brighton.example")
    } else {
        let Some(clean) = normalise_email(&raw_email) else {
            return message(400, "Please check that", "Please enter a valid email address.");
        };
        if store
            .all_people()
            .await?
            .iter()
            .any(|p| p.email.as_deref().is_some_and(|e| e.eq_ignore_ascii_case(&clean)))
        {
            return message(
                400,
                "Please check that",
                "That email is already assigned to another account.",
            );
        }
        clean
    };

    let raw_cg = form.get_field("cg_id").unwrap_or_default();
    let cg_id = if role == "super_admin" || raw_cg.trim().is_empty() {
        None
    } else {
        let Some(cg) = store.cg(raw_cg.trim()).await? else {
            return message(400, "Please check that", "Unknown cell group.");
        };
        Some(cg.id)
    };

    let (now, _ms, _offset, today) = crate::church_clock(env)?;
    let audit_actor = viewer.map_or(id.as_str(), |p| p.id.as_str());
    store
        .create_person(
            &id,
            &name,
            Some(&email),
            role,
            cg_id.as_deref(),
            today,
            audit_actor,
            now_ms,
        )
        .await?;

    let seed_starter = form.get_field("seed_starter").is_some_and(|v| v == "1" || v == "on");
    if seed_starter {
        let starter = [
            (
                "pnp",
                None,
                Source::Member,
                today - Duration::days(2),
                now - Duration::days(2),
            ),
            (
                "gw_event",
                None,
                Source::Member,
                today - Duration::days(1),
                now - Duration::days(1),
            ),
            ("verse", Some("Psalm 23:1".to_string()), Source::Admin, today, now),
        ];
        for (activity_type, value, source, occurred_on, recorded_at) in starter {
            let item_id = uuid::Uuid::new_v4().to_string();
            let ev = Event {
                id: item_id.clone(),
                item_id,
                kind: EventKind::Submitted,
                subject_id: id.clone(),
                actor_id: id.clone(),
                source,
                activity_type: Some(activity_type.into()),
                value,
                occurred_on: Some(occurred_on),
                recorded_at,
                requires_confirmation: false,
                note: None,
                request_key: None,
            };
            store.append(&ev, 0).await?;
        }
    }

    let sign_in = form.get_field("sign_in").is_some_and(|v| v == "1" || v == "on");
    if sign_in {
        let headers = Headers::new();
        headers.set("Location", &with_flash("/", "uat-account-created"))?;
        switch_cookies(&headers, &id)?;
        Ok(Response::empty()?.with_status(303).with_headers(headers))
    } else {
        crate::redirect(&with_flash("/uat", "uat-account-created"), None)
    }
}

async fn send_magic_link(
    req: &mut Request,
    env: &Env,
    store: &Store,
    current: Option<&(Person, bool)>,
    now_ms: i64,
) -> Result<Response> {
    let origin = auth::request_origin(req, env);
    let form = req.form_data().await?;
    let person_id = form.get_field("person_id").unwrap_or_default();
    let raw_email = form.get_field("email").unwrap_or_default();

    let person = if !person_id.trim().is_empty() {
        store.person(person_id.trim()).await?
    } else if let Some(clean) = normalise_email(&raw_email) {
        store.person_by_email(&clean).await?
    } else {
        return message(
            400,
            "Please check that",
            "Choose an account or enter a valid email address.",
        );
    };

    let Some(person) = person.filter(|p| p.is_active()) else {
        return message(
            404,
            "Account not found",
            "No active test account matched that email or ID.",
        );
    };
    let Some(email) = person.email.as_deref().and_then(normalise_email) else {
        return message(
            400,
            "No email on account",
            "Assign an email address to that test account before sending a magic link.",
        );
    };

    let token = auth::generate_token();
    let token_hash = sha256_hex(token.as_bytes());
    let expires_ms = now_ms + journey_core::MAGIC_LINK_TTL_SECS * 1000;
    store
        .create_magic_link(&token_hash, &person.id, &email, now_ms, expires_ms, None)
        .await?;

    let verify_url = format!("{origin}/auth/verify?token={token}");
    let (email_sent, email_note) = match auth::send_magic_link_email(env, &email, person.first_name(), &verify_url).await {
        Ok(true) => (
            true,
            "Email dispatched via Cloudflare binding (or logged in local dev). You can also open the direct test link below.".into(),
        ),
        Ok(false) => (
            false,
            "Email binding unavailable in this context; use the direct verification link below.".into(),
        ),
        Err(err) => {
            console_error!(
                "{{\"event\":\"uat_magic_link_email_error\",\"error\":\"{}\"}}",
                crate::json_escape(&err)
            );
            (
                false,
                "Email dispatch was rejected by Cloudflare (expected for unverified domains on Free tier). Use the direct verification link below.".into(),
            )
        }
    };

    let result = UatMagicLinkResult {
        name: person.name,
        email,
        verify_url,
        email_sent,
        email_note,
    };
    render_hub(env, store, current, None, String::new(), Some(result)).await
}

async fn submit_feedback(req: &mut Request, store: &Store, viewer: Option<&Person>, now_ms: i64) -> Result<Response> {
    let form = req.form_data().await?;
    let kind = match form.get_field("kind").unwrap_or_default().as_str() {
        "feature" | "ux" | "bug" | "other" => form.get_field("kind").unwrap_or_default(),
        _ => "feature".into(),
    };
    let title = form.get_field("title").unwrap_or_default().trim().to_string();
    let detail = form.get_field("detail").unwrap_or_default().trim().to_string();
    if title.is_empty() || title.chars().count() > 120 {
        return message(
            400,
            "Please check that",
            "Give your note a short title (up to 120 characters).",
        );
    }
    if detail.is_empty() || detail.chars().count() > 1500 {
        return message(
            400,
            "Please check that",
            "Add a brief description (up to 1500 characters).",
        );
    }
    let page_raw = form.get_field("page_path").unwrap_or_default().trim().to_string();
    let page_path = (!page_raw.is_empty()).then(|| page_raw.chars().take(200).collect::<String>());

    let id = uuid::Uuid::new_v4().to_string();
    store
        .insert_uat_feedback(
            &id,
            &kind,
            &title,
            &detail,
            page_path.as_deref(),
            viewer.map(|p| p.id.as_str()),
            viewer.map(|p| p.role_str()),
            now_ms,
        )
        .await?;

    let mut dest = with_flash("/uat", "uat-feedback-sent");
    dest.push_str("#feedback");
    crate::redirect(&dest, None)
}

async fn update_feedback_status(req: &mut Request, store: &Store, id: &str) -> Result<Response> {
    let form = req.form_data().await?;
    let status = form.get_field("status").unwrap_or_default();
    if !matches!(status.as_str(), "open" | "noted" | "done") {
        return message(400, "Please check that", "Invalid status.");
    }
    if !store.update_uat_feedback_status(id, &status).await? {
        return crate::not_found();
    }
    let mut dest = with_flash("/uat", "uat-feedback-updated");
    dest.push_str("#feedback");
    crate::redirect(&dest, None)
}
