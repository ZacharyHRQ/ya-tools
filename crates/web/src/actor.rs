//! Temporary "who is asking" stub. Intent 001 (login) replaces this file.
//!
//! Only when the Worker variable `DEV_ACTOR_PICKER` is "on" (the `dev`
//! environment, sample data only) does a `dev_person` cookie choose the person.
//! Everywhere else every page says sign-in isn't ready, so real members' data
//! can never be reached through this stub.

use worker::{Env, Request};

pub const COOKIE: &str = "dev_person";

pub fn picker_enabled(env: &Env) -> bool {
    env.var("DEV_ACTOR_PICKER")
        .map(|v| v.to_string() == "on")
        .unwrap_or(false)
}

/// The person id chosen with the dev picker, if any.
pub fn chosen_person(req: &Request) -> Option<String> {
    let cookies = req.headers().get("Cookie").ok()??;
    cookies.split(';').find_map(|c| {
        let (name, value) = c.trim().split_once('=')?;
        (name == COOKIE && !value.is_empty()).then(|| value.to_string())
    })
}

pub fn set_cookie(person_id: &str) -> String {
    format!("{COOKIE}={person_id}; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000")
}

/// Set once the person has seen the welcome guide, so it only opens automatically once.
pub const SEEN_GUIDE_COOKIE: &str = "seen_guide=1; Path=/; HttpOnly; SameSite=Lax; Max-Age=31536000";

pub fn seen_guide(req: &Request) -> bool {
    req.headers()
        .get("Cookie")
        .ok()
        .flatten()
        .is_some_and(|c| c.split(';').any(|kv| kv.trim() == "seen_guide=1"))
}
