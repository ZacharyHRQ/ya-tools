//! Pure-Rust helpers for passwordless magic-link email authentication:
//! FIPS 180-4 SHA-256 token hashing, email normalisation, and email copy.

use std::fmt::Write;

/// Magic-link token lifetime (15 minutes).
pub const MAGIC_LINK_TTL_SECS: i64 = 15 * 60;

/// Authenticated session cookie lifetime (30 days).
pub const SESSION_TTL_SECS: i64 = 30 * 24 * 60 * 60;

/// Rate-limit thresholds over a 15-minute window.
pub const MAX_LINKS_PER_EMAIL_15M: usize = 5;
pub const MAX_LINKS_PER_IP_15M: usize = 20;

/// Computes lowercase hex-encoded SHA-256 (FIPS 180-4) with no external dependencies.
pub fn sha256_hex(input: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (input.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity((input.len() + 9).div_ceil(64) * 64);
    padded.extend_from_slice(input);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        let _ = write!(out, "{word:08x}");
    }
    out
}

/// Validates and normalises an email address to lowercase, rejecting header-injection
/// characters, whitespace, or malformed local/domain parts.
pub fn normalise_email(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 254 {
        return None;
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    let (local, domain) = trimmed.split_once('@')?;
    if local.is_empty() || local.len() > 64 || domain.is_empty() || domain.contains('@') {
        return None;
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return None;
    }
    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') || domain.contains("..") {
        return None;
    }
    let valid_local = local
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+-/=?^_`{|}~.".contains(c));
    let valid_domain = domain.split('.').all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    });
    (valid_local && valid_domain).then(|| trimmed.to_ascii_lowercase())
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Returns `(plain_text, html)` bodies for the magic-link sign-in email.
pub fn magic_link_email_bodies(first_name: &str, verify_url: &str) -> (String, String) {
    let name = if first_name.trim().is_empty() {
        "there"
    } else {
        first_name.trim()
    };
    let text = format!(
        "Hi {name},\n\n\
         Use the link below to sign in to Brighton Journey:\n\n\
         {verify_url}\n\n\
         This sign-in link expires in 15 minutes and can only be used once.\n\
         If you didn't ask to sign in, you can safely ignore this email.\n"
    );

    let esc_name = escape_html(name);
    let esc_url = escape_html(verify_url);
    let html = format!(
        "<!doctype html><html><body style=\"margin:0;padding:24px;background:#f8f7f2;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;color:#1f2a24;\">\
         <div style=\"max-width:460px;margin:0 auto;background:#fdfcf9;border:1px solid #e2dfd5;border-radius:14px;padding:24px;\">\
         <h1 style=\"margin:0 0 12px;font-family:Georgia,serif;font-size:22px;color:#1f2a24;\">Sign in to Brighton Journey</h1>\
         <p style=\"margin:0 0 16px;font-size:15px;line-height:1.5;\">Hi {esc_name},</p>\
         <p style=\"margin:0 0 20px;font-size:15px;line-height:1.5;\">Tap the button below to continue your discipleship journey:</p>\
         <p style=\"margin:0 0 20px;\"><a href=\"{esc_url}\" style=\"display:inline-block;background:#2f5d50;color:#f7faf8;text-decoration:none;font-weight:600;font-size:15px;padding:12px 20px;border-radius:10px;\">Sign in to Brighton Journey</a></p>\
         <p style=\"margin:0 0 12px;font-size:13px;line-height:1.45;color:#555c56;\">This sign-in link expires in 15 minutes and can only be used once. If you didn't ask to sign in, you can safely ignore this email.</p>\
         <p style=\"margin:0;font-size:12px;line-height:1.4;color:#555c56;word-break:break-all;\">Or copy this link: {esc_url}</p>\
         </div></body></html>"
    );
    (text, html)
}
