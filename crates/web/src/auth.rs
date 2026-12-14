//! Passwordless email magic-link authentication via Cloudflare Email Routing (`send_email`).

use std::fmt::Write;

use journey_core::{
    MAGIC_LINK_TTL_SECS, MAX_LINKS_PER_EMAIL_15M, MAX_LINKS_PER_IP_15M, SESSION_TTL_SECS, magic_link_email_bodies,
    normalise_email, sha256_hex,
};
use worker::send::SendFuture;
use worker::{Env, Headers, Request, Response, Result, SendEmailBuilder, console_error, console_log};

use crate::actor;
use crate::store::Store;
use crate::views::{Chrome, LoginPage, LoginSentPage, LoginVerifyPage};
use crate::{html, message};

/// Generates a 256-bit hex token from two v4 UUIDs.
pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    bytes[..16].copy_from_slice(uuid::Uuid::new_v4().as_bytes());
    bytes[16..].copy_from_slice(uuid::Uuid::new_v4().as_bytes());
    let mut out = String::with_capacity(64);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

pub fn request_origin(req: &Request, env: &Env) -> String {
    if let Ok(origin) = env.var("APP_ORIGIN") {
        let s = origin.to_string();
        let trimmed = s.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Ok(url) = req.url() {
        let scheme = url.scheme();
        if let Some(host) = url.host_str() {
            return match url.port() {
                Some(port) => format!("{scheme}://{host}:{port}"),
                None => format!("{scheme}://{host}"),
            };
        }
    }
    String::new()
}

pub fn is_https(req: &Request) -> bool {
    req.url().is_ok_and(|u| u.scheme() == "https")
        || req
            .headers()
            .get("X-Forwarded-Proto")
            .ok()
            .flatten()
            .is_some_and(|v| v.eq_ignore_ascii_case("https"))
}

fn client_ip(req: &Request) -> Option<String> {
    req.headers()
        .get("CF-Connecting-IP")
        .ok()
        .flatten()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Dispatches a magic-link email using Cloudflare's `send_email` binding (`EMAIL`).
/// Never logs tokens, verify URLs, or recipient addresses.
pub async fn send_magic_link_email(
    env: &Env,
    to: &str,
    first_name: &str,
    verify_url: &str,
) -> std::result::Result<bool, String> {
    let from = env
        .var("EMAIL_FROM")
        .map(|v| v.to_string())
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "noreply@brighton-journey.example".to_string());
    let Ok(mailer) = env.send_email("EMAIL") else {
        return Ok(false);
    };
    let (text, html_body) = magic_link_email_bodies(first_name, verify_url);
    let builder = SendEmailBuilder::builder(&from, to, "Your sign-in link for Brighton Journey")
        .text(&text)
        .html(&html_body)
        .build();
    SendFuture::new(mailer.send_with_builder(&builder))
        .await
        .map_err(|e| e.to_string())?;
    console_log!("{{\"event\":\"magic_link_email_sent\"}}");
    Ok(true)
}

fn auth_chrome(env: &Env, title: &str, flash: Option<String>) -> Chrome {
    Chrome {
        title: title.to_string(),
        viewer_name: String::new(),
        dev_picker: false,
        signed_in_session: false,
        uat_enabled: actor::uat_enabled(env),
        flash,
        tabs: Vec::new(),
    }
}

pub fn login_page(env: &Env, flash: Option<String>) -> Result<Response> {
    let dev = actor::picker_enabled(env);
    html(LoginPage {
        chrome: auth_chrome(env, "Sign in", flash),
        dev_picker: dev,
    })
}

pub async fn request_login(mut req: Request, env: &Env, store: &Store, now_ms: i64) -> Result<Response> {
    let dev = actor::picker_enabled(env);
    let form = req.form_data().await?;
    let raw_email = form.get_field("email").unwrap_or_default();
    let Some(email) = normalise_email(&raw_email) else {
        return message(400, "Please check that", "Please enter a valid email address.");
    };

    let since_ms = now_ms - MAGIC_LINK_TTL_SECS * 1000;
    let email_key = sha256_hex(format!("email:{email}").as_bytes());
    let email_count = store.count_recent_login_requests(&email_key, since_ms).await?;
    let ip_opt = client_ip(&req);
    let ip_key = ip_opt.as_deref().map(|ip| sha256_hex(format!("ip:{ip}").as_bytes()));
    let ip_count = match &ip_key {
        Some(k) => store.count_recent_login_requests(k, since_ms).await?,
        None => 0,
    };

    store.record_login_request(&email_key, now_ms).await?;
    if let Some(k) = &ip_key {
        store.record_login_request(k, now_ms).await?;
    }

    if email_count >= MAX_LINKS_PER_EMAIL_15M || ip_count >= MAX_LINKS_PER_IP_15M {
        return message(
            429,
            "Please check your inbox",
            "You've asked for several sign-in links recently. Please wait a few minutes before requesting another.",
        );
    }

    let mut dev_verify_url = None;
    if let Some(person) = store.person_by_email(&email).await? {
        let token = generate_token();
        let token_hash = sha256_hex(token.as_bytes());
        let expires_ms = now_ms + MAGIC_LINK_TTL_SECS * 1000;
        let ip_hash = ip_key.as_deref();
        store
            .create_magic_link(&token_hash, &person.id, &email, now_ms, expires_ms, ip_hash)
            .await?;

        let origin = request_origin(&req, env);
        let verify_url = format!("{origin}/auth/verify?token={token}");
        if let Err(err) = send_magic_link_email(env, &email, person.first_name(), &verify_url).await {
            console_error!(
                "{{\"event\":\"magic_link_email_error\",\"error\":\"{}\"}}",
                crate::json_escape(&err)
            );
            if !dev {
                return message(
                    500,
                    "Unable to send email",
                    "We couldn't send your sign-in email right now. Please try again in a moment.",
                );
            }
        }
        if dev {
            dev_verify_url = Some(verify_url);
        }
    }

    html(LoginSentPage {
        chrome: auth_chrome(env, "Check your email", None),
        email,
        dev_verify_url,
    })
}

pub async fn verify_page(env: &Env, store: &Store, token: &str, now_ms: i64) -> Result<Response> {
    let clean = token.trim();
    let valid_shape = !clean.is_empty() && clean.len() <= 128 && clean.chars().all(|c| c.is_ascii_hexdigit());
    let person = if valid_shape {
        let hash = sha256_hex(clean.as_bytes());
        store.peek_valid_magic_link(&hash, now_ms).await?
    } else {
        None
    };

    html(LoginVerifyPage {
        chrome: auth_chrome(env, "Confirm sign-in", None),
        valid: person.is_some(),
        first_name: person.map(|p| p.first_name().to_string()).unwrap_or_default(),
        token: clean.to_string(),
    })
}

pub async fn consume_verify(mut req: Request, env: &Env, store: &Store, now_ms: i64) -> Result<Response> {
    let form = req.form_data().await?;
    let token = form.get_field("token").unwrap_or_default();
    let clean = token.trim();
    if clean.is_empty() || clean.len() > 128 || !clean.chars().all(|c| c.is_ascii_hexdigit()) {
        return html(LoginVerifyPage {
            chrome: auth_chrome(env, "Link expired", None),
            valid: false,
            first_name: String::new(),
            token: String::new(),
        });
    }

    let token_hash = sha256_hex(clean.as_bytes());
    let Some(person) = store.consume_magic_link(&token_hash, now_ms).await? else {
        return html(LoginVerifyPage {
            chrome: auth_chrome(env, "Link expired", None),
            valid: false,
            first_name: String::new(),
            token: String::new(),
        });
    };

    let session_token = generate_token();
    let session_hash = sha256_hex(session_token.as_bytes());
    let expires_ms = now_ms + SESSION_TTL_SECS * 1000;
    store
        .create_session(&session_hash, &person.id, now_ms, expires_ms)
        .await?;

    let destination = if person.seen_guide_at.is_none() && !actor::seen_guide(&req) {
        "/guide?first=1"
    } else {
        "/"
    };

    let headers = Headers::new();
    headers.set("Location", destination)?;
    headers.append("Set-Cookie", &actor::set_session_cookie(&session_token, is_https(&req)))?;
    headers.append("Set-Cookie", &actor::clear_cookie(actor::COOKIE))?;
    Ok(Response::empty()?.with_status(303).with_headers(headers))
}

pub async fn logout(req: &Request, store: &Store, now_ms: i64) -> Result<Response> {
    if let Some(token) = actor::session_token(req) {
        let hash = sha256_hex(token.as_bytes());
        store.revoke_session(&hash, now_ms).await?;
    }
    let headers = Headers::new();
    headers.set("Location", "/login?m=signed-out")?;
    headers.append("Set-Cookie", &actor::clear_cookie(actor::SESSION_COOKIE))?;
    headers.append("Set-Cookie", &actor::clear_cookie(actor::COOKIE))?;
    Ok(Response::empty()?.with_status(303).with_headers(headers))
}
