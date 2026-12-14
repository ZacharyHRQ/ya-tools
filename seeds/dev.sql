-- Sample people for the dev environment only. Never apply to production.
INSERT INTO cgs (id, name) VALUES
    ('hope', 'CG Hope'),
    ('joy',  'CG Joy');

INSERT INTO people (id, name, email, role, active, is_super_admin) VALUES
    ('huiting', 'Huiting',     'huiting@brighton.example', 'cgl',    1, 1),
    ('grace',   'Grace Tan',   'grace@brighton.example',   'cgl',    1, 0),
    ('daniel',  'Daniel Lim',  'daniel@brighton.example',  'member', 1, 0),
    ('joanna',  'Joanna Ong',  'joanna@brighton.example',  'member', 1, 0),
    ('marcus',  'Marcus Lee',  'marcus@brighton.example',  'member', 1, 0),
    ('priya',   'Priya Nair',  'priya@brighton.example',   'member', 1, 0),
    ('samuel',  'Samuel Koh',  'samuel@brighton.example',  'member', 1, 0),
    ('elijah',  'Elijah Chua', 'elijah@brighton.example',  'cgl',    1, 0),
    ('hannah',  'Hannah Lim',  'hannah@brighton.example',  'member', 1, 0),
    ('caleb',   'Caleb Tan',   'caleb@brighton.example',   'member', 1, 0);

INSERT INTO cg_memberships (person_id, cg_id, kind, from_date) VALUES
    ('grace',  'hope', 'cgl',    '2026-01-01'),
    ('daniel', 'hope', 'member', '2026-01-01'),
    ('joanna', 'hope', 'member', '2026-01-01'),
    ('marcus', 'hope', 'member', '2026-01-01'),
    ('priya',  'hope', 'member', '2026-01-01'),
    ('samuel', 'hope', 'member', '2026-01-01'),
    ('elijah', 'joy',  'cgl',    '2026-01-01'),
    ('hannah', 'joy',  'member', '2026-01-01'),
    ('caleb',  'joy',  'member', '2026-01-01');

-- A little history so the screens aren't empty (recorded_at = unix ms).
INSERT INTO events (id, item_id, kind, subject_id, actor_id, source, activity_type, value, occurred_on, recorded_at, requires_confirmation, note) VALUES
    ('s1',  's1',  'submitted',      'daniel', 'daniel', 'member', 'gospel',   'Mark',           '2026-03-02', 1772409600000, 1, NULL),
    ('s2',  's1',  'confirmed',      'daniel', 'grace',  'cgl',    NULL,       NULL,             NULL,         1773014400000, 0, NULL),
    ('s3',  's3',  'submitted',      'daniel', 'daniel', 'member', 'verse',    'John 3:16',      '2026-02-15', 1771113600000, 1, NULL),
    ('s4',  's3',  'confirmed',      'daniel', 'grace',  'cgl',    NULL,       NULL,             NULL,         1771545600000, 0, NULL),
    ('s5',  's5',  'submitted',      'daniel', 'daniel', 'member', 'verse',    'Romans 12:1',    '2026-09-28', 1790553600000, 1, NULL),
    ('s6',  's6',  'submitted',      'daniel', 'daniel', 'member', 'pnp',      NULL,             '2026-10-02', 1790899200000, 0, NULL),
    ('s7',  's7',  'submitted',      'daniel', 'daniel', 'member', 'gave',     '5–7% of income', '2026-10-04', 1791072000000, 0, NULL),
    ('s8',  's8',  'submitted',      'priya',  'priya',  'member', 'verse',    'Philippians 4:6','2026-10-02', 1790899200000, 1, NULL),
    ('s9',  's8',  'chat_requested', 'priya',  'grace',  'cgl',    NULL,       NULL,             NULL,         1791763200000, 0, 'Let’s chat about this one at CG on Friday.'),
    ('s10', 's10', 'submitted',      'marcus', 'grace',  'cgl',    'begin',    'Begin 1',        '2026-10-03', 1791676800000, 0, NULL),
    ('s11', 's11', 'submitted',      'samuel', 'samuel', 'member', 'pnp',      NULL,             '2026-06-05', 1780617600000, 0, NULL),
    ('s12', 's12', 'submitted',      'daniel', 'daniel', 'member', 'verse',    'Joshua 1:9',     '2026-12-01', 1796090400000, 1, NULL),
    ('s13', 's12', 'confirmed',      'daniel', 'grace',  'cgl',    NULL,       NULL,             NULL,         1796436000000, 0, NULL),
    ('s14', 's14', 'submitted',      'daniel', 'daniel', 'member', 'gw_event', NULL,             '2026-12-08', 1796695200000, 0, NULL),
    ('s15', 's15', 'submitted',      'grace',  'grace',  'member', 'verse',    'Psalm 119:105',  '2026-12-10', 1796868000000, 1, NULL),
    ('s16', 's16', 'submitted',      'hannah', 'hannah', 'member', 'pnp',      NULL,             '2026-12-05', 1796436000000, 0, NULL),
    ('s17', 's17', 'submitted',      'hannah', 'hannah', 'member', 'begin',    'Begin 1',        '2026-12-11', 1796954400000, 0, NULL);
