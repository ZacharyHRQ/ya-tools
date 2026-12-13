use journey_core::{magic_link_email_bodies, normalise_email, sha256_hex};

#[test]
fn sha256_matches_nist_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn email_normalisation_validates_and_rejects_injection() {
    assert_eq!(
        normalise_email("  Daniel.Lim@Brighton.EXAMPLE "),
        Some("daniel.lim@brighton.example".into())
    );
    assert_eq!(normalise_email("huiting@church.sg"), Some("huiting@church.sg".into()));

    for bad in [
        "",
        "   ",
        "not-an-email",
        "@example.com",
        "a@",
        "a@localhost",
        "a@b..c",
        ".a@example.com",
        "a.@example.com",
        "a b@example.com",
        "a@example.com\r\nBcc:evil@example.com",
        "a@@example.com",
        "a@-bad.example.com",
    ] {
        assert_eq!(normalise_email(bad), None, "expected None for {bad:?}");
    }
}

#[test]
fn magic_link_email_escapes_html_and_mentions_expiry() {
    let (text, html) = magic_link_email_bodies("Daniel <script>", "https://app.example/auth/verify?token=abc&x=1");
    assert!(text.contains("https://app.example/auth/verify?token=abc&x=1"));
    assert!(text.contains("15 minutes"));
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(html.contains("https://app.example/auth/verify?token=abc&amp;x=1"));
}
