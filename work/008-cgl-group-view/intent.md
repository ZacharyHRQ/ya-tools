# 008 – CGL group view: members by stage, box plot per area

**Status:** accepted 2026-11-18 by the developer as product owner. Decisions: `docs/designs/008-cgl-group-view.md` §1
**Originator:** team answers 2026-11-17 · **Product owner:** TBD (developer acting) · **Date:** 2026-11-18
**Source:** `work/feedback/2026-11-17-team-answers.md` (D1, D2, ideas 1 and 3);
drift items 1 and 2 in `work/feedback/2026-11-17-drift.md`.

## Problem

A CGL can only open one member at a time. To plan CG time or decide who to
check in with, they have to open every member and remember what they saw.
CGLs asked for "the proper breakdown: which members are at which stage in each
category", plus a box plot per category to see the CG's spread and average.
The earlier proposal to avoid plotting people was a misunderstanding: the box
plot is per area, not per person.

## Desired outcome

1. **CG overview (CGL only).** A grid of areas × stages. Each cell lists the
   members at that stage in that area, by name. Each name links to the
   member's journey. Members never reach this page.
2. **Box plot per area (CGL only).** For each area, the spread of the CG's
   stages (min, quartiles, max) with the CG average marked. One row per area,
   so areas are compared within the CG, never people.
3. Each member's overall stage (007) shown next to their name in the member
   list.
4. Framed for shepherding: a heading like "Who might value a check-in", never
   "behind" or "catching up".

## Affected users

CGLs only.

## Affected systems

`journey-core` (group stage table, box-plot statistics as a pure function),
`store.rs` (load all items for a CG in one query), new CGL template and route,
access rules (`access.rs`: a new action, CGL of this CG only).

## Constraints

- `privacy-rbac`: server-side check that the caller leads this CG. Another CG's
  CGL and every member get 404. Tests prove both.
- Giving appears only if `giving_visible_to_cgl` is on. Otherwise the Giving
  column and plot are left out entirely, not shown blank.
- Pending items count for nothing, as everywhere else.
- Box plot is server-rendered SVG (no JS chart library), readable on a phone.
- `pastoral-tone` wording, reviewed by the policy owner.

## Out of scope

- Any view above the CGL (zone, church). Never.
- Trends over time. Radar and insights (009).
- Showing any of this to members (the member-facing piece is the shared focus
  in 007).

## Open questions

1. Box plot of stage (0–4) or of category %? Stages are whole numbers, so with
   a small CG a box plot can look degenerate. Would a dot strip (one dot per
   member, unnamed) be clearer?
2. Average: mean or median? Include members who haven't logged anything this
   cycle?
3. With a yes/no area (Membership), plot it, or show "n of m baptised"?
4. Areas with stages still undefined: leave them out, or show "still being
   defined"?
5. Is the overview sorted by name within each cell, or by "last updated"?

## Acceptance (to be accepted, this intent needs…)

- [ ] Questions 1–5 decided by the product owner (1 with a CGL)
- [ ] Policy owner OK on the screen wording and the overview by name
- [ ] Product brief capability 4 signed off (proposed 2026-11-18)
