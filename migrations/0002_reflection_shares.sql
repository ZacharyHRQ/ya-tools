-- Design 011: reflections a member chose to share with their CG.
-- A row means "shared"; no row means private. Append-only like the event log:
-- a member stops sharing by deleting (voiding or withdrawing) the entry.
CREATE TABLE reflection_shares (
    item_id     TEXT PRIMARY KEY,                    -- the submitted event's item_id
    subject_id  TEXT NOT NULL REFERENCES people (id),
    recorded_at INTEGER NOT NULL                     -- unix milliseconds
);

CREATE INDEX reflection_shares_subject ON reflection_shares (subject_id);

CREATE TRIGGER reflection_shares_no_update BEFORE UPDATE ON reflection_shares
BEGIN SELECT RAISE(ABORT, 'reflection_shares are append-only'); END;
CREATE TRIGGER reflection_shares_no_delete BEFORE DELETE ON reflection_shares
BEGIN SELECT RAISE(ABORT, 'reflection_shares are append-only'); END;
