# 006 – Pro-rated tracking for prayer

**Status:** draft
**Originator:** TBD · **Product owner:** TBD · **Date:** 2026-10-26

> **Narrowed 2026-10-28:** Giving was removed from this intent by design 004.
> Giving is logged as months given, with no stage or target, so there is
> nothing to pro-rate. Read "giving and prayer" below as "prayer". Question 4
> about giving amounts is closed.

## Problem

Members join at different points in the cycle. If giving and prayer targets
assume a full cycle, a member who joins late will appear to be far behind —
which is discouraging and contradicts the app's purpose. Targets must scale
with the time a member has actually been part of the cycle.

## Desired outcome

Giving and prayer progress is measured against a target proportional to the
time from the member's join date to the cycle end (before the next cycle in
Jan 2027). A day-one member and a late joiner who are equally faithful over
their time see the same percentage.

Candidate formula, to be confirmed:

```
active_days      = cycle_end − max(join_date, cycle_start)
cycle_days       = cycle_end − cycle_start
pro_rated_target = full_target × active_days / cycle_days
progress_%       = min(100, actual / pro_rated_target × 100)
```

## Affected users

Members (their own %), CGLs (member breakdowns, group averages).

## Affected systems

Scoring module, member dashboard, CGL dashboard, radar chart, group averages.

## Constraints

- Cycle start/end and each member's join date are stored data.
- Must be a pure function with unit tests written **before** implementation,
  using worked examples checked by a CGL. Those tests get added to
  `.claude/protected-paths` once committed.
- The UI should explain pro-rating in encouraging terms (`pastoral-tone`).

## Out of scope

Defining the full giving/prayer targets themselves (intent 002).

## Open questions

1. Is the target measured against **elapsed** time (target so far, today) or the
   **whole remaining** cycle (final target)? E.g. mid-cycle, does a member see
   "on track" or "40% of the year's target"?
2. Granularity: daily, weekly, or monthly pro-rating?
3. Join date: account creation date, or a date the CGL sets?
4. What do giving and prayer measure — frequency (days prayed, times given) or
   amounts? (If giving involves money amounts, is that appropriate to record at
   all? → policy owner.)
5. What happens to someone who joins in the last few weeks of the cycle — minimum
   active period, or roll them into the next cycle?
6. Can a member exceed 100%?

## Acceptance (to be accepted, this intent needs…)

- [ ] Questions 1–6 decided by the product owner
- [ ] Question 4 reviewed by the policy owner
- [ ] At least 3 worked examples (day-one joiner, mid-cycle, late joiner) agreed by a CGL
