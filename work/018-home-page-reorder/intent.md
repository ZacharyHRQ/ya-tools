# 018 – Home page & modern engagement UX: log first, lower mental load, pastoral engagement

**Status:** building (accepted 2026-12-13; anchor docs updated)
**Originator:** developer & product owner · **Product owner:** Accepted (2026-12-13) · **Date:** 2026-12-13
**Touches:** 007 (member dashboard), 009 (radar + insights), 012 (goals on home), 008 (CGL group view)

## Problem

1. Logging buttons were buried 1,100px below Overall stage, CG focus, and the radar chart.
2. New members with 0 or 1 started areas saw "Stage 0 of 4 · Before Stage 1", an empty radar, and arbitrary Areas to grow (sometimes naming Giving by catalogue-order tie-break).
3. Members lacked gentle, low-friction daily engagement (daily verse reveal, recent stage-up celebration, private weekly rhythm, personal milestone badges), and leaders lacked a non-competitive 30-day engagement indicator.

## Desired outcome

1. **Action-first member home:** Greeting → Stage-up celebration (if any in past 7 days) → Weekly check-in + one-tap pills + Log something else → Your goals → Where you're growing → Today's verse → Personal rhythm & milestones → Shared CG focus → Overall stage & Progress summary (radar shown once `>= 3` shared categories have started; Giving never picked as an Area to grow on a zero tie-break; unified "First step ahead" wording).
2. **Leader engagement view:** Non-competitive 30-day active member count & rate (plus gentle "might appreciate a check-in" list) for CGLs (`/members`) and Zone Leader (`/`, `/zone/cgs/:id`).
3. **100% derived & pastoral:** Every rhythm, badge, celebration, and engagement number is derived from the append-only event log.
