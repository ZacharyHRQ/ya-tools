-- Sample people for the dev environment only. Never apply to production.
INSERT INTO cgs (id, name) VALUES ('hope', 'CG Hope');

INSERT INTO people (id, name, role) VALUES
    ('grace',  'Grace Tan',  'cgl'),
    ('daniel', 'Daniel Lim', 'member'),
    ('joanna', 'Joanna Ong', 'member'),
    ('marcus', 'Marcus Lee', 'member'),
    ('priya',  'Priya Nair', 'member'),
    ('samuel', 'Samuel Koh', 'member');

INSERT INTO cg_memberships (person_id, cg_id, kind, from_date) VALUES
    ('grace',  'hope', 'cgl',    '2026-01-01'),
    ('daniel', 'hope', 'member', '2026-01-01'),
    ('joanna', 'hope', 'member', '2026-01-01'),
    ('marcus', 'hope', 'member', '2026-01-01'),
    ('priya',  'hope', 'member', '2026-01-01'),
    ('samuel', 'hope', 'member', '2026-01-01');

-- A little history so the screens aren't empty (recorded_at = unix ms).
INSERT INTO events (id, item_id, kind, subject_id, actor_id, source, activity_type, value, occurred_on, recorded_at, requires_confirmation, note) VALUES
    ('s1', 's1', 'submitted', 'daniel', 'daniel', 'member', 'gospel', 'Mark',        '2026-03-02', 1772409600000, 1, NULL),
    ('s2', 's1', 'confirmed', 'daniel', 'grace',  'cgl',    NULL,     NULL,          NULL,         1773014400000, 0, NULL),
    ('s3', 's3', 'submitted', 'daniel', 'daniel', 'member', 'verse',  'John 3:16',   '2026-02-15', 1771113600000, 1, NULL),
    ('s4', 's3', 'confirmed', 'daniel', 'grace',  'cgl',    NULL,     NULL,          NULL,         1771545600000, 0, NULL),
    ('s5', 's5', 'submitted', 'daniel', 'daniel', 'member', 'verse',  'Romans 12:1', '2026-09-28', 1790553600000, 1, NULL),
    ('s6', 's6', 'submitted', 'daniel', 'daniel', 'member', 'pnp',    NULL,          '2026-10-02', 1790899200000, 0, NULL),
    ('s7', 's7', 'submitted', 'daniel', 'daniel', 'member', 'gave',   '5–9% of income', '2026-10-04', 1791072000000, 0, NULL),
    ('s8', 's8', 'submitted', 'priya',  'priya',  'member', 'verse',  'Philippians 4:6', '2026-10-02', 1790899200000, 1, NULL),
    ('s9', 's8', 'chat_requested', 'priya', 'grace', 'cgl', NULL,     NULL,          NULL,         1791763200000, 0, 'Let’s chat about this one at CG on Friday.'),
    ('s10', 's10', 'submitted', 'marcus', 'grace', 'cgl',   'begin',  'Begin 1',     '2026-10-03', 1791676800000, 0, NULL),
    ('s11', 's11', 'submitted', 'samuel', 'samuel', 'member', 'pnp',  NULL,          '2026-06-05', 1780617600000, 0, NULL);
