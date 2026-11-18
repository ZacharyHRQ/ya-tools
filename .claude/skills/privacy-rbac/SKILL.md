---
name: privacy-rbac
description: Use when designing or implementing authentication, data access, API endpoints, queries, exports, or anything that reads member data. Defines who may see and edit what.
---

# Privacy & role-based access

## Roles

| Role | Read | Write |
|---|---|---|
| Member / Mobs | Own profile and progress; reflections other members of their CG chose to share; the shared CG focus (no numbers, no names) | Own profile and activity log; whether each own reflection is private or shared with the CG |
| CGL | All members assigned to their CG (Giving only if `giving_visible_to_cgl`, default off); CG overview by name and per-area box plot; shared reflections, **not** private ones | Verify milestones; log or edit progress on behalf of assigned members |
| Admin (TBD — see intent 001) | Configuration, CG assignment | Categories, stages, cycles, accounts |

## Rules

- Enforce access server-side in the data layer. UI hiding is not authorization.
- Every endpoint that returns member data needs a test proving a different
  member, and a CGL of another CG, are denied.
- Writes made by a CGL on a member's behalf record `entered_by`.
- Simple username + password auth: hash with a modern algorithm (argon2/bcrypt),
  rate-limit login, never log passwords or session tokens.
- Collect only what's needed: name, CG, progress. No sensitive extras without
  policy owner sign-off. Giving is "gave this month" only: never amounts.
- No views above the CGL (zone, church) and no cross-CG data, now or on request.
- Requests for data outside the caller's scope return 404, not 403.
- Reflections (proposed 2026-11-18): private means only the author; shared
  means everyone in the author's CG. No CGL-only option. Never visible to
  another CG. A CGL logging on a member's behalf cannot attach one.
