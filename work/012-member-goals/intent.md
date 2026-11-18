# 012 – Member goals (month and year)

**Status:** accepted 2026-11-18 by the developer as product owner. Decisions: `docs/designs/012-member-goals.md` §1
**Originator:** team answers 2026-11-17 · **Product owner:** TBD (developer acting) · **Date:** 2026-11-18
**Source:** `work/feedback/2026-11-17-team-answers.md` (idea 10, D8).

## Problem

Stages describe the journey, but they don't capture what a member personally
plans next. The team wants members to set their own goals: short-term (this
month, e.g. finish a book) and long-term (this year, e.g. go on a missions
trip, invite a friend to stay in church).

## Desired outcome

1. A member can add a goal with a horizon (month or year) and short text, and
   optionally link it to an area.
2. A member can mark a goal done, or let it go, without judgement. Both are
   events in the log. Nothing is deleted.
3. Current goals show on the member's home screen.
4. Goals are set by the member only.

## Affected users

Members. CGLs: see Q1.

## Affected systems

New event kinds (`goal_set`, `goal_done`, `goal_dropped`), D1 migration, member
home template, a goal form.

## Constraints

- Append-only. A goal's state is replayed from its events.
- `pastoral-tone`: no "missed" or "failed" goals. A goal past its month is
  just "earlier goals".
- Goals don't count toward stages, points or the overall stage.

## Out of scope

Reminders and notifications. Goals set by the CGL. Shared or group goals.

## Open questions

1. Can the CGL see a member's goals (helpful for 1-on-1s), or are they private
   like reflections, with a share option?
2. Should a goal link to an activity type, so "go on a missions trip" closes
   itself when a trip is logged? Or free text only?
3. Does a month goal carry over automatically when the month ends?
4. Limit on how many goals are open at once?

## Acceptance (to be accepted, this intent needs…)

- [ ] Questions 1–4 decided by the product owner (1 with the policy owner)
