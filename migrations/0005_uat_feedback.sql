-- UAT feedback & feature requests (only exposed when UAT_TOOLS = "on").
CREATE TABLE uat_feedback (
    id            TEXT PRIMARY KEY,
    kind          TEXT NOT NULL CHECK (kind IN ('feature', 'bug', 'ux', 'other')),
    title         TEXT NOT NULL,
    detail        TEXT NOT NULL,
    page_path     TEXT,
    reporter_id   TEXT REFERENCES people (id),
    reporter_role TEXT,
    status        TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'noted', 'done')),
    created_at    INTEGER NOT NULL
);

CREATE INDEX uat_feedback_created ON uat_feedback (created_at DESC);
