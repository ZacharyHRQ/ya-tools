# 004 – Activity log + CGL confirmation queue

**Status:** accepted 2026-10-28 by the developer as product owner (merges former intents 004 and 005)
**Originator:** developer · **Product owner:** TBD · **Date:** 2026-10-27
**Brainstorm:** EGM `/egm:egm-brainstorm`, Goldfish review 2026-10-27. Full
analysis in the working file `concepts_brief.md` (not committed).

## Guiding principle

The app helps each person grow in faith and never compares them with anyone
else, because everyone's faith is individual. Screen test: every screen must
make sense if the CGL turned their phone round and showed it to the member
sitting next to them.

## Problem

Members track progress in a shared Canva workbook that they edit by hand. It's
hard to keep up to date. CGLs can't easily see **who has updated**, and there's
no way to confirm milestones such as memory verses. The aim is accountability
and easier updating, without making members feel like data points.

## Desired outcome

- Members log **single dated activities** (e.g. "attended PnP 14 Oct",
  "memorised Romans 12:1") against a stable activity type with structured
  fields (which gospel, verse reference, module). It takes seconds on a phone.
- A member's **stage** per category comes from the log, built from a small
  fixed set of rule kinds: count, distinct count, all-of, one-of, yes/no.
  Stages are never stored.
- **Trust by default.** Most activities count on the member's word. Only
  milestones flagged "needs confirming" (a per-milestone data setting; known
  cases: gospels read, memory verses) wait for the CGL.
- A pending item shows straight away in the member's log as "waiting to share
  with [CGL]". Only the stage step waits.
- **CGL queue:** Confirm ("Confirmed with [CGL]") or "Let's chat" (the item
  stays pending with a short note; the conversation happens in person, usually
  at the monthly CG meeting). There is **no hard reject**. Members can withdraw
  their own pending items.
- Items a CGL logs, for a member or for themselves, count immediately and show
  "added by [CGL]".
- **Corrections** are a void plus a new entry, never an edit. Members void their
  own entries. CGLs void entries for members of their CG, including a mistaken
  Confirm.
- **CGL member list** sorted by name, with each member's "last updated" date as
  a plain date: no markers, no "inactive" label.
- CGLs get a nudge when an item has been pending too long. Members are never
  flagged as "behind".
- **Giving** *(added 2026-10-28 in design 004)*: members log "I gave this
  month". No amounts, no percentages, no stage, and no CGL confirmation. The
  Giving card shows the months given in the cycle.
- **CG time is the main trigger:** members log together in the Works segment of
  the CG meeting, and the CGL confirms in person. No streaks, daily reminders
  or push notifications.

## Affected users

Members / Mobs, CGLs.

## Affected systems

Event log (append-only), activity-type catalogue and stage rules (seed data),
scoring function, member log view, CGL queue and member list, authorization.

## Constraints

- Append-only events; state is worked out by replaying them. Each event records
  the subject member, `entered_by`, confirmer, `source` (`member` / `cgl` /
  `import` / `admin`), `occurred_on`, `logged_at` and `confirmed_at`, and
  `requires_confirmation` as it was at log time.
- Domain §3 changes to the no-reject states. Proposed, pending owner sign-off.
- "Let's chat" notes are visible only to the member and their CGL. Nothing goes
  above the CGL: no zone or church views, now or on request.
- Server-side authorization from the current CG assignment, with denial tests
  for every endpoint (`privacy-rbac`).
- Unresolved domain values (Q1–Q9) stay configurable data.
- Small Rust web app, mobile-friendly, built by one developer.

## Out of scope

- Prayer's stage calculation (intent 006). PnP attendance is still logged here.
- Any amount, percentage or stage for Giving.
- Importing Canva history / backdating to Jan 2026 (later; `source = import` reserved).
- Dashboards, charts, points, insights, and stage counts per category (007–009).
- The "mobs" role, group or meeting. Admin UI (config is seed data).
- Email or push notifications; replies on notes.
- Equipping "100% of a module" and Evangelism "invitee stayed" (deferred).

## Open questions (can go into the spec as open)

1. How a "Let's chat" item ends: CGL soft-close, expiry, or never. Note
   visibility and permanence. Free text or a fixed label.
2. Dates and cycles: the activity date decides the cycle (proposed);
   confirmation allowed after cycle end; date bounds.
3. Stage 0 and order: "not started" wording; "highest stage with all lower
   stages met" rule.
4. CGL self-progress: unverified as a provisional exception? Who may read a
   CGL's own data?
5. CG changes: current-assignment access (proposed), co-leader queues, fallback
   for orphaned items. Depends on 001.
6. Rollout target: the rest of the 2026 cycle or the 2027 cycle; whether Canva
   stays the source of truth until import.
7. Evangelism invitee data: count only, entries not linked to the invitee, or
   defer stages 3–4.

## Acceptance (to be accepted, this intent needs…)

- [ ] Product owner accepts the guiding principle, trust by default, and no hard reject
- [ ] Policy owner reviews the domain §3 change and the CGL self-progress exception
- [ ] Intent 001 defines CG membership and CGL assignment (needed for queue routing)
