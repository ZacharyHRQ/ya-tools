-- Design 012: member-set goals, as an append-only log of goal events.
CREATE TABLE goal_events (
    seq         INTEGER PRIMARY KEY AUTOINCREMENT, -- replay order
    id          TEXT NOT NULL UNIQUE,
    goal_id     TEXT NOT NULL,
    member_id   TEXT NOT NULL REFERENCES people (id),
    kind        TEXT NOT NULL CHECK (kind IN ('set', 'done', 'let_go')),
    horizon     TEXT CHECK (horizon IN ('month', 'year')), -- set only
    period      TEXT,                                      -- set only: YYYY-MM or YYYY
    text        TEXT,                                      -- set only
    area        TEXT,                                      -- set only, optional
    recorded_at INTEGER NOT NULL                           -- unix milliseconds
);

CREATE INDEX goal_events_member ON goal_events (member_id, seq);

CREATE TRIGGER goal_events_no_update BEFORE UPDATE ON goal_events
BEGIN SELECT RAISE(ABORT, 'goal_events are append-only'); END;
CREATE TRIGGER goal_events_no_delete BEFORE DELETE ON goal_events
BEGIN SELECT RAISE(ABORT, 'goal_events are append-only'); END;
