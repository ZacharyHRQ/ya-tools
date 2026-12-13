//! Who is asking: real magic-link session cookie (`bj_session`) and, only when
//! `DEV_ACTOR_PICKER = "on"`, the dev person picker cookie (`dev_person`).

use worker::{Env, Request};

pub const COOKIE: &str = "dev_person";
pub const SESSION_COOKIE: &str = "bj_session";

pub fn picker_enabled(env: &Env) -> bool {
    env.var("DEV_ACTOR_PICKER")
        .map(|v| v.to_string() == "on")
        .unwrap_or(false)
}

pub fn uat_enabled(env: &Env) -> bool {
    env.var("UAT_TOOLS").map(|v| v.to_string() == "on").unwrap_or(false)
}

fn cookie_value(req: &Request, name: &str) -> Option<String> {
    let cookies = req.headers().get("Cookie").ok()??;
    cookies.split(';').find_map(|c| {
        let (k, v) = c.trim().split_once('=')?;
        (k == name && !v.is_empty()).then(|| v.to_string())
    })
}

/// The raw session token from the `bj_session` cookie, if present.
pub fn session_token(req: &Request) -> Option<String> {
    cookie_value(req, SESSION_COOKIE)
}

pub fn set_session_cookie(token: &str, secure: bool) -> String {
    let sec = if secure { "; Secure" } else { "" };
    format!("{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000{sec}")
}

pub fn clear_cookie(name: &str) -> String {
    format!("{name}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
}

/// The person id chosen with the dev picker, if any.
pub fn chosen_person(req: &Request) -> Option<String> {
    cookie_value(req, COOKIE)
}

pub fn set_cookie(person_id: &str) -> String {
    format!("{COOKIE}={person_id}; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000")
}

/// Set once the person has seen the welcome guide, so it only opens automatically once.
pub const SEEN_GUIDE_COOKIE: &str = "seen_guide=1; Path=/; HttpOnly; SameSite=Lax; Max-Age=31536000";

pub fn seen_guide(req: &Request) -> bool {
    cookie_value(req, "seen_guide").is_some_and(|v| v == "1")
}
