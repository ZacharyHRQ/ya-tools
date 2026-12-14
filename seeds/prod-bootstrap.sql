-- Production bootstrap: run once on a fresh production D1 database after migrations.
-- Replace REPLACE_WITH_HUITING_EMAIL with Huiting's real email address before executing.
-- After signing in via /login, Huiting can create CGs, CGLs, and members inside /admin.

INSERT INTO people (id, name, email, role, active, is_super_admin)
VALUES ('huiting', 'Huiting', 'REPLACE_WITH_HUITING_EMAIL', 'cgl', 1, 1)
ON CONFLICT (id) DO NOTHING;
