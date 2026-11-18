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
| 001 | Auth & roles — members and CGLs log in; privacy enforced | intent: draft | — |
| 002 | Encode the Brighton Journey as data + scoring module | intent: draft (domain doc populated; blocked on Q1–Q9) | domain doc |
| 003 | Profile & disclaimer gate | not started | 001 |
| 004 | Activity log, Giving + CGL confirmation queue (merged with 005) | spec: accepted → plan | 001 (stubbed), 002 |
| 005 | *(merged into 004)* | — | — |
| 006 | Per-cycle areas + pro-rating: Prayer, Giving (stages again), Equipping (rewritten 2026-11-18) | building (Prayer stages wait on unprotecting the worked examples) | 002 |
| 007 | Member dashboard: overall stage + shared CG focus (cumulative chart deferred) | building (deployed to dev) | 004, 006 |
| 008 | CGL group view: members by stage per area + dot strip with CG average | building (deployed to dev) | 006 |
| 009 | Per-member radar + insights | not started | 007 |
| 010 | Cycle rollover / admin | not started | all |
| 011 | Reflections: private or shared with the CG | building (deployed to dev; needs pastor sign-off) | 004 |
| 012 | Member goals (month and year) | building (deployed to dev) | 004 |
| 013 | CG trend over time (CGL only, no individuals) | building (deployed to dev; pastor still to answer Q7) | 008 |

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
