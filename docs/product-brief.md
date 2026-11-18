# Product Brief – Discipleship Journey Tracker

**Owner:** Product owner (TBD) · **Policy owner:** Pastor / ministry lead (TBD)
**Last reviewed:** 2026-11-18

> Standing truth about what this app is and why it exists. Changes rarely.
> Intents and specs must not contradict it; if one needs to, change this brief
> first, with product owner and policy owner sign-off.

## Purpose

A key discipleship tool for Young Adults (YA), designed to lay the foundation
for them to graduate to BA (Brighton Adult). It helps members and their Cell
Group Leaders see growth across the 9 areas of the Brighton Journey over a
cycle.

## What this app is not

The app is **merely a tool for discipleship** — not a competition, and not a
measure of faith. This is shown to every member as a disclaimer and governs
every design decision (see `.claude/skills/pastoral-tone`).

## Users and roles

| Role | Who | Can |
|---|---|---|
| **Member / Mobs** | YA in a cell group | View and edit only their own profile and progress. Encouraged to keep their own data up to date. |
| **CGL** | Cell Group Leader | View all assigned CG members; view aggregated stats; verify milestones; edit/update member progress on their behalf when needed. |
| **Admin** | TBD (see intent 001) | Manage CGs, CGL assignments, accounts, categories, cycles. |

Authentication: simple username and password.

## Core capabilities

1. **Profile & disclaimer** — name, CG; disclaimer/instruction sheet on first
   use and always reachable.
2. **9 categories & stage progression** — tied to the Brighton Journey
   (defined in `docs/domain/brighton-journey.md`).
   - **CGL verification** for verifiable milestones (e.g. reading gospels,
     memorised verses) before they count as complete.
   - **Pro-rated tracking** for prayer, from the member's join date to cycle
     end.
   - **Giving** is logged as the months a member gave: no amounts and no
     percentages of income. Its stages come from the share of months given
     since joining *(proposed 2026-11-18 from team feedback, pending owner
     sign-off; replaces the 2026-10-28 "no stage" proposal)*.
   - **Per cycle:** PnP attended, months given and Equipping lessons count
     fresh each cycle and are pro-rated. Everything else counts whenever it
     happened *(proposed 2026-11-18, pending owner sign-off)*.
   - **Overall stage:** each member has one overall stage (the lowest stage
     reached in every area) shown alongside the per-area breakdown
     *(proposed 2026-11-18, pending owner sign-off)*.
3. **Home dashboard** — the 9 areas, each grounded by a bible verse, and a
   **cumulative progress chart** of points over time (not just a checklist).
   - **Shared CG focus** *(proposed 2026-11-18, pending owner sign-off)*: every
     member sees what their CG is "growing together in" and has "room to grow
     together in", in words only, with no numbers and no names.
   - **Goals** *(proposed 2026-11-18, pending owner sign-off)*: members set
     their own short-term (month) and long-term (year) goals.
   - **Reflections** *(proposed 2026-11-18, pending owner and policy sign-off)*:
     when logging, a member can keep a reflection private (only them) or share
     it with their whole CG. There is no CGL-only option.
4. **CGL analytics & group insights** *(reworded 2026-11-18 from team feedback, pending owner sign-off)*
   - Member list sorted by name with each member's "last updated" date, and a
     per-member view of their journey.
   - Radar chart of one member's categories as percentages, with no group overlay.
   - Per-member insights: 2 strengths (highest stages), 2 **areas to grow**
     (lowest stages). These compare a person's own areas, never people.
   - **CG overview (CGL only):** which members are at which stage in each
     area, by name, so the CGL knows who might value a check-in.
   - **Box plot per area (CGL only):** the spread of the CG's stages in each
     area, with the CG average marked.
   - Group figures are for the CGL's own CG only, to guide shepherding. No
     rankings or leaderboards, nothing comparative shown to members, and no
     views above the CGL.

## Guiding principles

0. **Everyone's faith is individual.** The app helps each person grow and never
   compares them with anyone else in front of members. Test for every member
   screen: it must make sense if the CGL turned their phone round and showed it
   to the member next to them. CGL-only views may lay out the CG by name to help
   the CGL shepherd *(reworded 2026-11-18, pending owner sign-off)*.
1. **Discipleship, not competition.** No leaderboards or rankings; members never
   see member-to-member comparison.
2. **Privacy is trust.** A member's data is visible only to them and their CGL,
   except a reflection the member chooses to share with their CG
   *(proposed 2026-11-18, pending policy sign-off)*.
3. **Encourage, don't judge.** Late joiners are pro-rated; language is about growth.
4. **Relationship first.** Insights exist to help CGLs shepherd, not to grade.
5. **Low effort to use.** Logging should take seconds, on a phone.

## Cycle

Progress is tracked per cycle. The current cycle ends before the next cycle
starts in **Jan 2027**. Cycle dates are data; the app must support more than one cycle.

## Success looks like

- Members update their own progress regularly without being chased.
- CGLs use insights in 1-on-1s and group planning.
- Members and leaders describe the app as encouraging.
- Measures: TBD with product owner (e.g. % of members active weekly, verification turnaround).

## Out of scope (for now)

- Public or cross-CG rankings of any kind.
- Social features (feeds, comments between members). Reflections a member
  shares with their CG are the one exception: read-only, no comments.
- Integration with other church systems.
- Native mobile apps (mobile-friendly web is enough).

## Open questions

- Who is the product owner, and who is the policy owner?
- What is the difference, if any, between **Member** and **Mobs**?
- Is this build targeting the remainder of the 2026 cycle or the 2027 cycle?
