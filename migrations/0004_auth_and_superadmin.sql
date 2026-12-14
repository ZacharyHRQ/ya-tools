-- Intents 001 + 017: passwordless email magic-link authentication,
-- Super Admin / Zone Leader flag, active/inactive status, and admin audit log.
-- Purely additive so populated D1 databases upgrade without rebuilding `people`.

ALTER TABLE people ADD COLUMN email TEXT;
ALTER TABLE people ADD COLUMN active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1));
ALTER TABLE people ADD COLUMN is_super_admin INTEGER NOT NULL DEFAULT 0 CHECK (is_super_admin IN (0, 1));
ALTER TABLE people ADD COLUMN seen_guide_at INTEGER;

CREATE UNIQUE INDEX people_email_unique ON people (LOWER(email)) WHERE email IS NOT NULL;

CREATE TABLE magic_links (
    token_hash TEXT PRIMARY KEY,
    person_id  TEXT NOT NULL REFERENCES people (id),
    email      TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL,
    used_at    INTEGER,
    request_ip TEXT
);

CREATE INDEX magic_links_person_created ON magic_links (person_id, created_at);
CREATE INDEX magic_links_email_created ON magic_links (email, created_at);

CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY,
    person_id  TEXT NOT NULL REFERENCES people (id),
    created_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL,
    revoked_at INTEGER
);

CREATE INDEX sessions_person ON sessions (person_id);

CREATE TABLE login_requests (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    key_hash   TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX login_requests_key_time ON login_requests (key_hash, created_at);

CREATE TABLE admin_audit_log (
    seq         INTEGER PRIMARY KEY AUTOINCREMENT,
    id          TEXT NOT NULL UNIQUE,
    actor_id    TEXT NOT NULL REFERENCES people (id),
    action      TEXT NOT NULL,
    target_id   TEXT NOT NULL,
    detail      TEXT,
    recorded_at INTEGER NOT NULL
);

CREATE TRIGGER admin_audit_no_update BEFORE UPDATE ON admin_audit_log
BEGIN SELECT RAISE(ABORT, 'admin_audit_log is append-only'); END;
CREATE TRIGGER admin_audit_no_delete BEFORE DELETE ON admin_audit_log
BEGIN SELECT RAISE(ABORT, 'admin_audit_log is append-only'); END;
