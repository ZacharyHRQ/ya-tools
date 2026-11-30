# 007 – Member dashboard: overall stage and shared CG focus

**Status:** accepted 2026-11-18 by the developer as product owner. Decisions: `docs/designs/007-member-dashboard.md` §1
**Originator:** team answers 2026-11-17 · **Product owner:** TBD (developer acting) · **Date:** 2026-11-18
**Source:** `work/feedback/2026-11-17-team-answers.md` (D3, D5, Q-A);
drift items 3 and 5 in `work/feedback/2026-11-17-drift.md`.

## Problem

A member sees each area on its own, but nothing says where they are on the
journey as a whole. The team wants "their respective stages": one overall
stage, with the breakdown by area. They don't want it to read as a tier.

Members also have no sense of the CG growing together. The team liked the
proposal of a shared focus ("very good, no change"): what the group is
growing in together, without numbers.

## Desired outcome

1. **Overall stage.** The member's home screen shows one overall stage, which
   is the lowest stage reached in every area ("growth is holistic"), with the
   per-area breakdown right below it. Wording is about the next step ("To
   reach stage 3 together across every area: …"), never a grade.
2. **Shared CG focus.** Every member sees two short lines about their own CG:
   "Growing together in: Word, Good Works" and "Room to grow together in:
   Missions, Evangelism". No numbers, no names, no per-person data.
3. Both are derived from the log on every request. Nothing is stored.

## Affected users

Members (both). CGLs see the same focus line for their CG, and each member's
overall stage in the 008 overview.

## Affected systems

`journey-core` (`overall_stage(views)`, `cg_focus(members' views)`), the
member home template, the CG membership query in `store.rs`.

## Constraints

- `pastoral-tone`: no rank words. The overall stage must not look like a badge
  or league.
- `privacy-rbac`: the focus is computed server-side from the member's own CG
  only. Its output must not reveal any one member. That's why there is a
  minimum group size (Q3).
- Areas with undefined stages (Q1, Q5, Q10, Prayer before 006) must not cap
  the overall stage silently. See Q2.

## Out of scope

- Points and the cumulative chart. The original 007 scope stays listed in the
  index, but its rules (domain §5 "Points") are TBD, so it moves to a later
  intent.
- Radar and per-member insights (009).

## Open questions

1. Who sees the overall stage: the member, the CGL, or both?
2. While some areas have no defined stage yet (Giving thresholds, Prayer
   pro-rating, Evangelism stage 4…), does the overall stage skip those areas
   or wait until all are defined?
3. Minimum CG size for the shared focus (e.g. 4 members), and what it shows
   below that.
4. Focus rule: by the CG's average stage per area, or by how many members
   reached stage ≥ 1? Tie-break?
5. Membership is yes/no. An unbaptised member is overall stage 1 at most
   (domain Q11). Intended?
6. Are 9 or 10 areas counted (domain Q1)?
7. Should the focus line count only active members (logged in this cycle)?

## Acceptance (to be accepted, this intent needs…)

- [ ] Questions 1–7 decided by the product owner (5 and 6 with the team)
- [ ] Policy owner OK on the shared focus wording and minimum group size
- [ ] Worked examples for the overall stage added to domain §7
