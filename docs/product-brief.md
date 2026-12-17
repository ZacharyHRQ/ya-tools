# Product Brief – Discipleship Journey Tracker

**Owner:** Product owner (accepted 2026-12-13) · **Policy owner:** Pastor / ministry lead (TBD)
**Last reviewed:** 2026-12-13

> Standing truth about what this app is and why it exists. Changes rarely.
> Intents and specs must not contradict it; if one needs to, change this brief
> first, with product owner and policy owner sign-off.

## Purpose

A key discipleship tool for Young Adults (YA), designed to lay the foundation
for them to graduate to BA (Brighton Adult). It helps members and their Cell
Group Leaders see growth across the 10 categories of the Brighton Journey.

## What this app is not

The app is **merely a tool for discipleship** — not a competition, and not a
measure of faith. This is shown to every member as a disclaimer and governs
every design decision (see `.claude/skills/pastoral-tone`).

## Users and roles

| Role | Who | Can |
|---|---|---|
| **Member / Mobs** | YA in a cell group | View and edit only their own profile and progress. Encouraged to keep their own data up to date. |
| **CGL** | Cell Group Leader | View all assigned CG members; view aggregated stats & 30-day CG engagement rate; verify members' milestones; edit/update member progress on their behalf when needed; add or mark inactive members of their own CG. A CGL's own verifiable milestones wait for the Zone Leader. |
| **Super Admin / Zone Leader** | Zone leader (Huiting) | Manage CGs, CGL assignments, accounts, and roles across the YA zone; view all YA CGs (one CG at a time, no CG-vs-CG rankings) and each member's journey; verify CGLs' own verifiable milestones. Member-only **Giving** and private reflections remain strictly private to the member. |

Authentication *(updated 2026-12-13)*: passwordless email magic-link sign-in via Cloudflare Email Routing (`send_email` binding) with an admin-managed roster (Super Admin across the zone; CGLs within their own CG).

## Core capabilities

1. **Profile & disclaimer** — name, CG; disclaimer/instruction sheet on first
   use and always reachable.
2. **10 categories & stage progression** — tied to the Brighton Journey
   (defined in `docs/domain/brighton-journey.md`).
   - **CGL verification** for verifiable milestones (e.g. reading gospels,
     memorised verses) before they count as complete.
   - **All-time vs per-year tracking** *(updated 2026-12-13)*: Giving, Prayer, and
     Equipping count per calendar year (1 January–31 December) with carryover
     for Overall Stage; all other categories track all counted entries across time.
   - **Giving** *(updated 2026-11-27)* is logged using percentage-of-income
     bands (`<5% of income`, `5–7% of income`, `7–9% of income`, `≥10% of income`), kept
     member-only (`giving_visible_to_cgl = false`) with 4 stages.
   - **Overall stage:** each member has one overall stage (the lowest stage
     reached in every shared staged area) shown alongside the per-category
     breakdown *(proposed 2026-11-18, pending owner sign-off)*.
3. **Home dashboard** — member home (intents 018 and 020): the **journey map**
   at the top (one road, four stages, the member's own place and next step; each
   stage opens its page) *(added 2026-12-16, pending policy owner sign-off)*, then
   weekly check-in and one-tap logging, followed by personal goals, active growth
   ("Where you're growing"), daily verse practice, private personal weekly
   rhythm & derived milestone badges, stage-up celebration moments, a per-member **category snapshot radar** (shown once 3 shared
   categories have started), and strengths/areas-to-grow insights alongside the
   10 categories (each grounded by a bible verse).
   - **Shared CG focus** *(proposed 2026-11-18, pending owner sign-off)*: every
     member sees what their CG is "growing together in" and has "room to grow
     together in", in words only, with no numbers and no names.
   - **Goals** *(proposed 2026-11-18, pending owner sign-off)*: members set
     their own short-term (month) and long-term (year) goals.
   - **Reflections** *(updated 2026-11-27, pending policy sign-off)*: when
     logging, a member's reflection defaults to sharing with their CG, with the
     option to keep it private (only them). There is no CGL-only option.
   - **Library & Verse quiz** *(updated 2026-11-30)*: stages guide, memory
     verses, books list, and self-paced practice quiz inside the Library tab.
4. **CGL & Zone Leader analytics & group insights** *(updated 2026-12-13)*
   - Member list sorted by name with each member's "last updated" date, and a
     per-member view of their journey.
   - **30-day engagement rate (CGL & Zone Leader only):** non-competitive share
     of active CG/zone members who logged in the last 30 days, plus who might
     appreciate a gentle check-in.
   - Radar chart of one member's categories as percentages, with no group overlay.
   - Per-member insights: 2 strengths (highest stages), 2 **areas to grow**
     (lowest stages, shown once 3 shared categories have started; Giving is
     never picked by a zero tie-break). These compare a person's own areas, never people.
   - **CG overview (CGL & Zone Leader):** which members are at which stage in each
     area, by name, so the leader knows who might value a check-in.
   - **Box plot / dot strip per area (CGL & Zone Leader):** the spread of the
     CG's stages in each area, with the CG average marked.
   - Group figures are scoped to the CGL's own CG (or one CG at a time for the
     Zone Leader, Huiting), to guide shepherding. No rankings or leaderboards,
     nothing comparative shown to members, and no CG-vs-CG comparison.

## Guiding principles

0. **Everyone's faith is individual.** The app helps each person grow and never
   compares them with anyone else in front of members. Test for every member
   screen: it must make sense if the CGL turned their phone round and showed it
   to the member next to them. CGL-only views may lay out the CG by name to help
   the CGL shepherd *(reworded 2026-11-18, pending owner sign-off)*.
1. **Discipleship, not competition.** No leaderboards, CG-vs-CG rankings, or
   member-to-member comparisons anywhere. Personal weekly rhythm and derived
   milestone badges are private to the member and gently worded.
2. **Privacy is trust.** A member's data is visible only to them, their CGL,
   and the YA Zone Leader (Huiting, one CG at a time), except a reflection the
   member chooses to share with their CG. Member-only **Giving** and private
   reflections are never shown to CGLs or the Zone Leader.
3. **Encourage, don't judge.** Late joiners are pro-rated; language is about growth.
4. **Relationship first.** Insights exist to help CGLs shepherd, not to grade.
5. **Low effort to use.** Logging should take seconds, on a phone.

## Tracking window

*(Updated 2026-11-27)* Cycles were dropped: all categories count all-time
activity rather than resetting annually. (Historical cycle notes remain in
`docs/domain/brighton-journey.md` and `work/006-pro-rated-tracking/`.)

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
