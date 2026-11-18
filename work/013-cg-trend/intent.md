# 013 – CG trend over time (CGL only)

**Status:** accepted 2026-11-18 by the developer as product owner; **pastor still to answer Q7**. Decisions: `docs/designs/013-cg-trend.md` §1
**Originator:** feedback 2026-10-30, item 17 (z) · **Product owner:** TBD (developer acting) · **Date:** 2026-11-18
**Source:** `work/feedback/2026-10-30-dev-preview.md` (#17: "a chart to see
speed of progress: how fast the CG is growing or which direction it's
trending"); `work/feedback/2026-10-30-discussion-points.md` point 1 (trend
for the CGL, no individuals).

## Problem

The CGL's "Your CG by area" (design 008) shows where the CG is today. It
can't show movement: whether the group is growing, holding steady or has gone
quiet, or which areas have moved this season. CGLs plan CG time and the twice-yearly Zone review (May and December) partly on that direction. Today
they'd have to remember last month's picture.

## Desired outcome

1. On the CGL's Members tab, a small chart per CG showing how the group has
   moved through the cycle, month by month.
2. Two candidate measures (Q1):
   - **Activity:** entries logged per month across the CG. Simple, and
     reflects engagement.
   - **Growth:** the CG's average stage per area at the end of each month,
     replayed from the log as it stood then.
3. A plain-words summary under the chart, e.g. "More logged in October than
   September" or "Prayer and Good Works moved up this quarter". It never says
   "behind" or "falling".
4. Everything is derived from the append-only log by replaying it up to each
   month's end. Nothing new is stored.

## Affected users

CGLs only. Members never see it.

## Affected systems

`journey-core` (a pure "as of date" replay: item state and area views up to
a cut-off date, then the group mean per month), the CGL Members page, and an
SVG chart rendered server-side like the design 008 dot strip.

## Constraints

- **No individuals.** The chart is per CG or per area. No line, dot or label
  for one person, and no drill-down from the trend to names. Design 008
  already covers who is where.
- No comparison with other CGs and no view above the CGL (product brief).
- `pastoral-tone`: show direction as encouragement or as a prompt for the
  CGL, never as a grade. Quiet months are normal (holidays, exams).
- Late joiners are scaled as in design 006. A member who joins mid-cycle must
  not pull the average down in the months before they joined.
- A replay as of a date must use when an entry **counted** (confirmed,
  voided), not only when it happened. Check that the log records enough for
  this: `recorded_at` on each event.

## Out of scope

- Per-member trends (each member's own page already shows their journey).
- Forecasts ("on track to reach stage 3 by December").
- Exports, and anything shown to members.

## Open questions

1. **Measure:** activity per month, growth (average stage per area per
   month), or both?
2. **Shape:** one line for the whole CG, small lines per area, or a
   month × area heat grid?
3. **Window:** this cycle only, or across cycles once 010 exists?
4. **Does an entry count from the day it happened, or from the day it
   counted** (confirmed by the CGL)? Is that the same for every area?
5. **Small CGs:** below how many members should the trend be hidden, since a
   one-member change moves the line a lot? Design 007 uses 4.
6. Is the summary sentence wanted, or the chart alone?
7. Does the pastor want this at all? Discussion point 1 asked whether a group
   trend could turn into pressure ("our CG is behind").

## Acceptance (to be accepted, this intent needs…)

- [ ] Questions 1–6 decided by the product owner, with a CGL for 1–2
- [ ] Question 7 answered by the pastor
- [ ] Worked example: a 5-member CG over 3 months, with the expected chart
      values, agreed by a CGL
