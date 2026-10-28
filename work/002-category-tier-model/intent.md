# 002 – Encode the Brighton Journey as data

**Status:** draft — blocked on `docs/domain/brighton-journey.md`
**Originator:** TBD · **Product owner:** TBD · **Date:** 2026-10-26

## Problem

Every feature — logging, verification, pro-rating, dashboards, radar, insights,
averages — depends on the categories, stages, and scoring rules. These are
defined in `docs/domain/brighton-journey.md`, but the app has no data model or
scoring module that implements them, so each feature would otherwise invent its
own interpretation.

## Desired outcome

- A data model for categories, verses, stages, milestones, and cycles.
- Seed data generated from the domain doc (nothing hard-coded).
- One pure scoring module that turns the activity + verification log into
  points, stages, category %, strengths, and areas to improve.
- The domain doc's worked examples pass as unit tests.

## Affected users

Indirectly all — no UI in this intent.

## Affected systems

Data model, seed data, scoring module.

## Constraints

- Must match `docs/domain/brighton-journey.md` exactly.
- Must support multiple cycles.
- Follows the `scoring-domain` skill.

## Out of scope

- Pro-rating formula (intent 006) — the module exposes a hook for it.
- Any UI. Editing categories in-app (intent 010).

## Open questions

All content and scoring questions live in the domain doc, sections 1–6. This
intent can be accepted once these are resolved there:

- [ ] Section 1 – the 9 categories, verses, which are verifiable
- [ ] Section 2 – stages and criteria
- [ ] Section 5 – points, %, tie-breaks, stage decrease
- [ ] Section 6 – cycle dates and carry-over
- [ ] Section 7 – at least 3 worked examples agreed by a CGL
