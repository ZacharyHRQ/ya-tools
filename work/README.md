# Work index

Anchors every intent must respect: `docs/product-brief.md`,
`docs/domain/brighton-journey.md`. New intents: `/egm-brainstorm` or the
`intent-template` skill.

Each number is one unit of work moving through the artifact chain:

```
/egm-brainstorm → work/NNN/intent.md
/egm-draft      → docs/designs/NNN-slug.md   (the spec)
/egm-review + /egm-resolve, then human accept
plan mode       → work/NNN/plan.md
code + tests → PR
```

| # | Intent | Status | Depends on |
|---|---|---|---|
| 001 | Auth & roles — email sign-in; Admin-only accounts; privacy enforced | deferred to next pass (email sign-in + Admin-only agreed 2026-11-27) | — |
| 002 | Encode the Brighton Journey as data + scoring module | done in `journey-core` + `catalogue.toml` (Q1–Q12 resolved 2026-11-27) | domain doc |
| 003 | Profile & disclaimer gate | not started (deferred with 001) | 001 |
| 004 | Activity log, Giving + CGL confirmation queue (merged with 005) | building (deployed to dev) | 001 (stubbed), 002 |
| 005 | *(merged into 004)* | — | — |
| 006 | Per-cycle areas + pro-rating | superseded 2026-11-27 (cycles dropped; all-time tracking + Prayer stages live) | 002 |
| 007 | Member dashboard: overall stage + shared CG focus (cumulative points chart skipped) | building (deployed to dev) | 004 |
| 008 | CGL group view: members by stage per area + dot strip with CG average | building (deployed to dev) | 004 |
| 009 | Per-member radar + insights (strengths & areas to grow) | building (deployed to dev) | 007 |
| 010 | Admin: CGs, CGL assignments & accounts *(cycles dropped)* | merged into 017 (2026-12-04: the zone leader is the admin) | 001 |
| 011 | Reflections: private or shared with the CG (defaults to shared 2026-11-27) | building (deployed to dev; needs pastor sign-off) | 004 |
| 012 | Member goals (month and year) | building (deployed to dev) | 004 |
| 013 | CG trend over time (CGL only, no individuals; rolling 6-month window) | building (deployed to dev; pastor still to answer Q7) | 008 |
| 015 | Library: milestone stages, memory verses, books to read (Library tab replaces Quiz) | building (design `015-library-and-per-year.md` accepted, plan approved 2026-11-30) | 002 |
| 016 | Per-year counting for Giving, Prayer and Equipping (calendar year; Giving averages band values) | building (with 015; plan in `work/015-milestone-library/plan.md`) | 002, 015 |
| 017 | Zone leader role: sees every YA CG, verifies CGLs, manages accounts (absorbs 010), corrections *(contradicts brief: no views above CGL)* | intent: draft (scope answered 2026-12-04; needs pastor sign-off on anchor changes) | 001 |
| 018 | Home page: log first, lead with progress; insights only when meaningful; one name for "not started" *(changes domain §5 insights rule)* | intent: draft (2026-12-05, from UX walk-through) | 007, 009 |

Status values: `intent: draft` → `intent: accepted` → `spec: draft` →
`spec: accepted` → `plan: approved` → `building` → `in review` → `done`.

## Gates

| Artifact | Who accepts |
|---|---|
| intent.md | Product owner |
| design (`docs/designs/NNN-slug.md`) | After `/egm-review` findings are resolved: product owner; policy owner (pastor) resolves flagged tone/privacy concerns |
| plan.md | Engineer |
| PR | Code owner (never Claude) |
| Production deploy | Release manager |

## intent.md template

```markdown
# NNN – Title

**Status:** draft | accepted | rejected
**Originator:** · **Product owner:** · **Date:**

## Problem
## Desired outcome
## Affected users
## Affected systems
## Constraints
## Out of scope
## Open questions
## Acceptance (to be accepted, this intent needs…)
```
