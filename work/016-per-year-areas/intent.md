# 016 – Per-year counting for Giving, Prayer and Equipping

**Status:** accepted 2026-11-30 by the developer as product owner (domain Q13–Q15 closed; ministry sign-off pending)
**Originator:** `Milestone Library.docx` (2026-11-30), split from intent 015 (D6) · **Product owner:** TBD (developer acting) · **Date:** 2026-11-30
**Source:** `docs/source/2026-11-30-milestone-library/`; `docs/domain/brighton-journey.md` §6

## Problem

The team's latest requirements word Giving ("give an average of … during the
year"), Prayer ("attend … PnP gatherings during the year") and Equipping
Stage 4 ("during the year") per year. Since 2026-11-27 the app counts every
area all-time, so a member who attended 10 PnP two years ago still shows
Prayer Stage 4 today.

## Desired outcome

1. Stages in Giving, Prayer and Equipping count only entries dated within the
   current year. Other areas keep counting all-time.
2. When a new year starts, these three areas start again from their first
   step. This is the only place a stage can decrease.
3. Everything is still derived from the append-only log by filtering on entry
   date. Nothing new is stored as truth.
4. Wording at the year boundary stays gentle: "a fresh year for Prayer", never
   "you dropped a stage".

## Affected users

Members (their own journey, overall stage, radar, insights) and CGLs (group
view, trend), since these three areas feed all of them (Giving only for the
member).

## Affected systems

- Catalogue: a per-area `window = "year"` flag (data, not code).
- `journey-core`: area views, overall stage, insights, group and trend take an
  "as of" date and apply the window. Trend (013) already replays "as of" a date.
- Web: area pages, My journey and the Library describe the window.
- Tests: worked examples across a year boundary.

## Constraints

- `pastoral-tone`: a reset is a new season, not a loss. Never show a red
  down-arrow or "fell to Stage 1".
- No pro-rating by join date (stays dropped).
- Giving stays member-only.

## Out of scope

- Bringing back cycles for any other area.
- Admin-managed cycle dates (010).

## Decisions (2026-11-30)

1. **Q13:** the year is the calendar year (Jan–Dec) in the church's time zone.
   Mid-year joiners meet the same criteria.
2. **Q14:** members keep logging a band. Band values (2.5 / 7 / 10) are
   averaged over the year: average ≥ 5 → Stages 2–3, ≥ 10 → Stage 4. Needs a
   new `average` rule kind and a numeric value per band option in the
   catalogue.
3. **Q15:** members can view their past years' stages for these areas.
4. **Overall stage:** Prayer and Equipping use the higher of this year's
   and last year's stage, so 1 January never lowers anyone's Overall stage.

## Open questions (for the spec)

- Radar, insights, the CGL group view and the trend in January: current
  year only, or the same "higher of two years" as Overall?
- Can CGLs see a member's past years (Prayer, Equipping), or members only?

## Acceptance

- [x] Q13–Q15 answered (2026-11-30)
- [x] Overall stage at the year boundary decided
- [ ] Pastor consulted on year-boundary wording
