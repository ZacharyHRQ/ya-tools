# 011 – Reflections: private or shared with the CG

**Status:** accepted 2026-11-18 by the developer as product owner; **pastor sign-off still needed**. Decisions: `docs/designs/011-shared-reflections.md` §1
**Originator:** team answers 2026-11-17 · **Product owner:** TBD (developer acting) · **Date:** 2026-11-18
**Source:** `work/feedback/2026-11-17-team-answers.md` (D7, Q-C);
drift item 8 in `work/feedback/2026-11-17-drift.md`.

## Problem

A member can add a reflection when they log something, and only they can read
it (`crates/journey-core/src/events.rs:100`, `crates/web/src/lib.rs:496`). The
team wants members to choose between keeping a reflection private and sharing
it with their CG. "With the CG" means everyone in the cell group. There is no
CGL-only option.

## Desired outcome

1. When logging, the member picks **Private** (default) or **Share with my CG**.
2. A shared reflection is readable by everyone in the member's CG, including
   the CGL, on a CG page that lists recent shared reflections with the
   activity they belong to. Read-only: no comments, no reactions.
3. A private reflection stays readable by its author only, as today.
4. A member can stop sharing a reflection later. That is a new event, so the
   log stays append-only.

## Affected users

Members (write, read shared), CGLs (read shared).

## Affected systems

Event payload (`events.rs`: a `shared` flag on `Submitted`, plus a new
`ReflectionUnshared` event or similar), D1 schema migration, logging form,
a new CG reflections page, `access.rs` (a "read shared reflections of my CG"
action), access tests.

## Constraints

- **Policy owner sign-off required.** This moves personal writing from private
  to peer-visible and is the one exception to product brief principle 2.
- Default is Private. Sharing is a clear, deliberate choice, never pre-ticked.
- Server-side access: another CG, and members of other CGs, get 404. Tests
  prove it.
- A CGL logging on a member's behalf still cannot attach a reflection.
- Existing reflections stay private. No migration may share them.

## Out of scope

Comments, likes, notifications, feeds across CGs.

## Open questions

1. Can a member edit a shared reflection, or only unshare and write a new one?
2. When a member moves to another CG, do their shared reflections move with
   them, stay with the old CG, or become private?
3. Does a reflection disappear when its activity is voided or withdrawn?
4. Does the CGL need a way to hide a shared reflection (e.g. something that
   should have been private)?
5. How long are shared reflections listed: this cycle, or always?

## Acceptance (to be accepted, this intent needs…)

- [ ] Policy owner sign-off on sharing with the whole CG
- [ ] Questions 1–5 decided by the product owner (4 with the policy owner)
