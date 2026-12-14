-- Idempotent UAT environment seed data (apply ONLY to brighton-journey-uat).
INSERT OR IGNORE INTO cgs (id, name) VALUES
    ('uat-hope',  'UAT · CG Hope'),
    ('uat-joy',   'UAT · CG Joy'),
    ('uat-grace', 'UAT · CG Grace');

INSERT OR IGNORE INTO people (id, name, email, role, active, is_super_admin) VALUES
    ('uat-huiting', 'Huiting (UAT Zone Leader)', 'huiting.uat@brighton.example', 'cgl',    1, 1),
    ('uat-grace',   'Grace Tan (UAT CGL)',       'grace.uat@brighton.example',   'cgl',    1, 0),
    ('uat-elijah',  'Elijah Chua (UAT CGL)',     'elijah.uat@brighton.example',  'cgl',    1, 0),
    ('uat-daniel',  'Daniel Lim (UAT Active)',   'daniel.uat@brighton.example',  'member', 1, 0),
    ('uat-hannah',  'Hannah Lim (UAT Stage-Up)', 'hannah.uat@brighton.example',  'member', 1, 0),
    ('uat-priya',   'Priya Nair (UAT Chat)',     'priya.uat@brighton.example',   'member', 1, 0),
    ('uat-samuel',  'Samuel Koh (UAT Quiet)',    'samuel.uat@brighton.example',  'member', 1, 0),
    ('uat-caleb',   'Caleb Tan (UAT New)',       'caleb.uat@brighton.example',   'member', 1, 0);

INSERT INTO cg_memberships (person_id, cg_id, kind, from_date)
SELECT 'uat-grace', 'uat-hope', 'cgl', '2026-01-01'
WHERE NOT EXISTS (SELECT 1 FROM cg_memberships WHERE person_id = 'uat-grace' AND cg_id = 'uat-hope' AND kind = 'cgl');

INSERT INTO cg_memberships (person_id, cg_id, kind, from_date)
SELECT 'uat-daniel', 'uat-hope', 'member', '2026-01-01'
WHERE NOT EXISTS (SELECT 1 FROM cg_memberships WHERE person_id = 'uat-daniel' AND cg_id = 'uat-hope' AND kind = 'member');

INSERT INTO cg_memberships (person_id, cg_id, kind, from_date)
SELECT 'uat-priya', 'uat-hope', 'member', '2026-01-01'
WHERE NOT EXISTS (SELECT 1 FROM cg_memberships WHERE person_id = 'uat-priya' AND cg_id = 'uat-hope' AND kind = 'member');

INSERT INTO cg_memberships (person_id, cg_id, kind, from_date)
SELECT 'uat-samuel', 'uat-hope', 'member', '2026-01-01'
WHERE NOT EXISTS (SELECT 1 FROM cg_memberships WHERE person_id = 'uat-samuel' AND cg_id = 'uat-hope' AND kind = 'member');

INSERT INTO cg_memberships (person_id, cg_id, kind, from_date)
SELECT 'uat-elijah', 'uat-joy', 'cgl', '2026-01-01'
WHERE NOT EXISTS (SELECT 1 FROM cg_memberships WHERE person_id = 'uat-elijah' AND cg_id = 'uat-joy' AND kind = 'cgl');

INSERT INTO cg_memberships (person_id, cg_id, kind, from_date)
SELECT 'uat-hannah', 'uat-joy', 'member', '2026-01-01'
WHERE NOT EXISTS (SELECT 1 FROM cg_memberships WHERE person_id = 'uat-hannah' AND cg_id = 'uat-joy' AND kind = 'member');

INSERT INTO cg_memberships (person_id, cg_id, kind, from_date)
SELECT 'uat-caleb', 'uat-joy', 'member', '2026-01-01'
WHERE NOT EXISTS (SELECT 1 FROM cg_memberships WHERE person_id = 'uat-caleb' AND cg_id = 'uat-joy' AND kind = 'member');

INSERT OR IGNORE INTO events (id, item_id, kind, subject_id, actor_id, source, activity_type, value, occurred_on, recorded_at, requires_confirmation, note) VALUES
    ('uat-e1',  'uat-e1',  'submitted',      'uat-daniel', 'uat-daniel', 'member', 'gospel',   'Mark',           '2026-03-02', 1772409600000, 1, NULL),
    ('uat-e2',  'uat-e1',  'confirmed',      'uat-daniel', 'uat-grace',  'cgl',    NULL,       NULL,             NULL,         1773014400000, 0, NULL),
    ('uat-e3',  'uat-e3',  'submitted',      'uat-daniel', 'uat-daniel', 'member', 'verse',    'John 3:16',      '2026-02-15', 1771113600000, 1, NULL),
    ('uat-e4',  'uat-e3',  'confirmed',      'uat-daniel', 'uat-grace',  'cgl',    NULL,       NULL,             NULL,         1771545600000, 0, NULL),
    ('uat-e5',  'uat-e5',  'submitted',      'uat-daniel', 'uat-daniel', 'member', 'verse',    'Romans 12:1',    '2026-09-28', 1790553600000, 1, NULL),
    ('uat-e6',  'uat-e6',  'submitted',      'uat-daniel', 'uat-daniel', 'member', 'pnp',      NULL,             '2026-10-02', 1790899200000, 0, NULL),
    ('uat-e7',  'uat-e7',  'submitted',      'uat-daniel', 'uat-daniel', 'member', 'gave',     '5–7% of income', '2026-10-04', 1791072000000, 0, NULL),
    ('uat-e8',  'uat-e8',  'submitted',      'uat-daniel', 'uat-daniel', 'member', 'verse',    'Joshua 1:9',     '2026-12-01', 1796083200000, 1, NULL),
    ('uat-e9',  'uat-e8',  'confirmed',      'uat-daniel', 'uat-grace',  'cgl',    NULL,       NULL,             NULL,         1796428800000, 0, NULL),
    ('uat-e10', 'uat-e10', 'submitted',      'uat-daniel', 'uat-daniel', 'member', 'gw_event', NULL,             '2026-12-08', 1796688000000, 0, NULL),
    ('uat-e11', 'uat-e11', 'submitted',      'uat-hannah', 'uat-hannah', 'member', 'pnp',      NULL,             '2026-12-12', 1797033600000, 0, NULL),
    ('uat-e12', 'uat-e12', 'submitted',      'uat-hannah', 'uat-hannah', 'member', 'begin',    'Begin 1',        '2026-12-13', 1797120000000, 0, NULL),
    ('uat-e13', 'uat-e13', 'submitted',      'uat-priya',  'uat-priya',  'member', 'verse',    'Philippians 4:6','2026-10-02', 1790899200000, 1, NULL),
    ('uat-e14', 'uat-e13', 'chat_requested', 'uat-priya',  'uat-grace',  'cgl',    NULL,       NULL,             NULL,         1791763200000, 0, 'Let’s chat about this one at CG on Friday.'),
    ('uat-e15', 'uat-e15', 'submitted',      'uat-grace',  'uat-grace',  'member', 'verse',    'Psalm 119:105',  '2026-12-10', 1796860800000, 1, NULL),
    ('uat-e16', 'uat-e16', 'submitted',      'uat-samuel', 'uat-samuel', 'member', 'pnp',      NULL,             '2026-06-05', 1780617600000, 0, NULL);

INSERT OR IGNORE INTO uat_feedback (id, kind, title, detail, page_path, reporter_id, reporter_role, status, created_at) VALUES
    ('uat-fb-1', 'ux',      'Home action buttons feel fast and calm', 'Tested one-tap logging and daily verse recall on 390px mobile viewport.', '/',      'uat-daniel',  'member',      'noted', 1797033600000),
    ('uat-fb-2', 'feature', 'Add CSV export for Zone overview',       'Would love a printable summary of CG stage spreads before yearly retreat.',  '/admin', 'uat-huiting', 'super_admin', 'open',  1797120000000);
