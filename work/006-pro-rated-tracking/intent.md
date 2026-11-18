# 006 – Per-cycle areas and pro-rating (Prayer, Giving, Equipping)

**Status:** accepted 2026-11-18 by the developer as product owner (rewritten the same day from team feedback). Decisions on the open questions: `docs/designs/006-per-cycle-and-pro-rating.md` §1
**Originator:** team answers 2026-11-17 · **Product owner:** TBD (developer acting) · **Date:** 2026-10-26, rewritten 2026-11-18
**Source:** `work/feedback/2026-11-17-team-answers.md` (D6, Q-B);
drift items 6 and 7 in `work/feedback/2026-11-17-drift.md`.

> **History:** first written for Prayer and Giving. Narrowed to Prayer on
> 2026-10-28 by design 004, when Giving lost its stages. Widened again on
> 2026-11-18: the team says PnP attended, months given and Equipping lessons
> count fresh each year and are the pro-rated ones, and Giving gets stages
> from the share of months given.

## Problem

Today every area restarts each cycle: `Counting::new`
(`crates/journey-core/src/journey.rs:185`) drops every item dated outside the
cycle. The team wants the opposite for most areas. Good Works, friends
invited, gospels read and the rest should count whenever they happened. Only
three things restart each cycle: PnP attended, months given and Equipping
lessons.

Those three are also the ones where joining late hurts. A member who joins in
August can't attend ten PnPs by December. Their targets have to scale with the
time they've been in the cycle, or a faithful late joiner looks far behind.

Giving shows only months given today, with no stage. The team wants Giving
staged by the share of months given since joining.

## Desired outcome

1. **Per-cycle flag as data.** The catalogue marks which activity types count
   per cycle (`pnp`, `gave`, `lesson`). Only those are filtered to the cycle.
   Everything else counts from any date.
2. **Pro-rated stages** for Prayer, Giving and Equipping. Stage thresholds
   scale with active time in the cycle:
   ```
   active_days      = cycle_end − max(join_date, cycle_start)
   cycle_days       = cycle_end − cycle_start
   pro_rated_target = ceil(full_target × active_days / cycle_days)
   ```
   A day-one member and a late joiner who are equally faithful over their time
   reach the same stage.
3. **Giving gets stages:** share of months given out of the months since
   `max(join_date, cycle_start)`, against four thresholds (domain Q5). Still no
   amounts, never confirmed, and still hidden from the CGL unless
   `giving_visible_to_cgl`.
4. **Prayer gets stages** (1 / 3 / 8 / 10 PnP, pro-rated) instead of a bare
   count.
5. The UI says, in encouraging words, that targets are scaled to when the
   member joined (`pastoral-tone`).
6. Per-cycle stages can drop at the start of a new cycle. Other areas never
   drop.

## Affected users

Members (their own stages), CGLs (member breakdowns, the CG overview in 008).

## Affected systems

`catalogue/catalogue.toml` (per-cycle flag, Prayer and Giving stage rules),
`journey-core` (`Counting`, a new pro-rated rule kind, Giving stages), member
join date in D1 (new column or derived), area cards and the welcome guide.

## Constraints

- Pure functions in `journey-core`, with tests written first from worked
  examples a CGL has agreed (domain §7).
- Join date is stored data, never inferred from the first log entry.
- Pro-rating and per-cycle are catalogue data, not hard-coded area ids.
- Append-only log unchanged. Nothing is stored except entries.

## Out of scope

- Cycle rollover and admin (010).
- Points and the cumulative chart (007).
- Whether Giving is shown to CGLs: stays `giving_visible_to_cgl`.

## Open questions

1. **Giving thresholds** (domain Q5): e.g. 25% / 50% / 75% / every month?
2. Is the target **so far** (elapsed time, "on track today") or **whole
   remaining cycle** (final target)? Mid-cycle, does a day-one member with 5
   PnP show stage 2 or 3?
3. Granularity: daily or monthly? (Members update monthly at CG.)
4. **Join date:** account creation, or a date the CGL sets? What about
   existing members at launch (sheet: backdate to Jan 2026)?
5. A member who joins in the last weeks of a cycle: minimum active period, or
   roll into the next cycle?
6. Equipping stage 3 ("100% of ≥1 module") when a module spans two cycles
   (domain Q12). And how is "100% of a module" recorded: a lesson count per
   module, or a "completed module" entry?
7. Rounding: `ceil` (never lower than 1) as above, or nearest?

## Acceptance (to be accepted, this intent needs…)

- [ ] Questions 1–7 decided by the product owner (1 and 6 with the team)
- [ ] At least 3 worked examples (day-one, mid-cycle, late joiner) for each of
      Prayer, Giving and Equipping, agreed by a CGL and added to domain §7
- [ ] Domain §4 and §6 changes signed off
