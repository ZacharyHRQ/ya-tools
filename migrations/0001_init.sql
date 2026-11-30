-- Design 004: people, CG membership, and the append-only event log.

CREATE TABLE people (
    id   TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('member', 'cgl'))
);

CREATE TABLE cgs (
    id   TEXT PRIMARY KEY,
    name TEXT NOT NULL
);

-- Read at request time to decide who leads whom; never copied onto events.
CREATE TABLE cg_memberships (
    person_id TEXT NOT NULL REFERENCES people (id),
    cg_id     TEXT NOT NULL REFERENCES cgs (id),
    kind      TEXT NOT NULL CHECK (kind IN ('member', 'cgl')),
    from_date TEXT NOT NULL,
    to_date   TEXT
);

CREATE TABLE events (
    seq                   INTEGER PRIMARY KEY AUTOINCREMENT, -- replay order
    id                    TEXT NOT NULL UNIQUE,
    item_id               TEXT NOT NULL,
    kind                  TEXT NOT NULL CHECK (kind IN ('submitted', 'confirmed', 'chat_requested', 'withdrawn', 'voided')),
    subject_id            TEXT NOT NULL REFERENCES people (id),
    actor_id              TEXT NOT NULL REFERENCES people (id),
    source                TEXT NOT NULL CHECK (source IN ('member', 'cgl', 'import', 'admin')),
    activity_type         TEXT,
    value                 TEXT,
    occurred_on           TEXT,              -- YYYY-MM-DD, church-local date
    recorded_at           INTEGER NOT NULL,  -- unix milliseconds
    requires_confirmation INTEGER NOT NULL DEFAULT 0,
    note                  TEXT,
    request_key           TEXT UNIQUE
);

CREATE INDEX events_subject ON events (subject_id, seq);
CREATE INDEX events_item ON events (item_id);

-- The log is append-only: the database itself refuses edits and deletes.
CREATE TRIGGER events_no_update BEFORE UPDATE ON events
BEGIN SELECT RAISE(ABORT, 'events are append-only'); END;
CREATE TRIGGER events_no_delete BEFORE DELETE ON events
BEGIN SELECT RAISE(ABORT, 'events are append-only'); END;
