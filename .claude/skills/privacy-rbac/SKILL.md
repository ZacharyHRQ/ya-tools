---
name: privacy-rbac
description: Use when designing or implementing authentication, data access, API endpoints, queries, exports, or anything that reads member data. Defines who may see and edit what.
---

# Privacy & role-based access

## Roles

| Role | Read | Write |
|---|---|---|
| Member / Mobs | Own profile and progress; reflections other members of their CG chose to share; the shared CG focus (no numbers, no names) | Own profile and activity log; whether each own reflection is private or shared with the CG |
| CGL | All active members assigned to their CG (Giving only if `giving_visible_to_cgl`, default off); CG overview by name, 30-day CG engagement rate, and per-area box plot; shared reflections, **not** private ones | Verify members' milestones (own verifiable milestones wait for Super Admin); log or edit progress on behalf of assigned members; add or deactivate members in their own CG |
| Super Admin / Zone Leader (Huiting) | Zone CG list & per-CG overviews (one CG at a time, no CG-vs-CG rankings), all active members' journeys (Giving & private reflections excluded), 30-day zone/CG engagement rate, admin directory | Create/manage CGs, accounts, roles, CG assignments, active status; verify CGLs' (and covered) milestones; log or edit progress on members' behalf |

## Rules

- Enforce access server-side in the data layer. UI hiding is not authorization.
- Every endpoint that returns member data needs a test proving a different
  member, and a CGL of another CG, are denied.
- Writes made by a CGL or Super Admin on a member's behalf record `entered_by`.
- Passwordless email magic-link auth: generate high-entropy tokens, store only
  SHA-256 token hashes in `magic_links` and `sessions`, expire magic links in
  15 minutes, enforce single-use via POST confirmation (safe against email
  link scanners), issue `HttpOnly; SameSite=Lax` (`Secure` over HTTPS) session
  cookies, rate-limit login requests with anti-enumeration responses, and never
  log raw tokens, magic-link URLs, or session cookies.
- Collect only what's needed: name, email (for sign-in), CG, progress. No
  sensitive extras without policy owner sign-off. Giving uses percentage-of-income
  bands only: never dollar amounts.
- Scope above CGL is strictly limited to the Super Admin / Zone Leader role
  (`super_admin`, Huiting), one CG at a time, with no CG-vs-CG comparison.
- Requests for data outside the caller's scope return 404, not 403.
- Reflections (proposed 2026-11-18): private means only the author; shared
  means everyone in the author's CG. No CGL-only option. Never visible to
  another CG or the Zone Leader's cross-CG list. A CGL logging on a member's behalf cannot attach one.
