---
name: discipleship_elephant
description: Project context for the Discipleship Journey Tracker. Use when brainstorming, drafting, or reviewing any design (EGM /egm-brainstorm, /egm-draft, /egm-review) or whenever you need the big picture of this app — purpose, users, domain, constraints, existing designs.
---

# Discipleship Journey Tracker – Elephant context

A discipleship tool for Young Adults (YA) that lays the foundation for them to
graduate to BA. Members track growth across the 9 Brighton Journey categories;
Cell Group Leaders (CGLs) verify milestones and see group insights.
**A tool for discipleship — never a competition or a measure of faith.**

## Read these, in order

1. `docs/product-brief.md` – purpose, roles, principles, scope.
2. `docs/domain/brighton-journey.md` – categories, stages, verification,
   pro-rating, scoring. Business-logic source of truth. Never fill its TBDs with guesses.
3. `docs/designs/SITEMAP.md` – existing designs and their status.
4. `work/README.md` – intents, their status and dependencies.
5. The intent being designed: `work/NNN-slug/intent.md`.
6. `docs/source/README.md` – raw ministry inputs (meeting notes, milestone
   sheet) behind the anchor docs. Evidence only: where it disagrees with an
   anchor doc, the anchor doc wins and the gap becomes an open question.

## Constraints every design must honour

- `.claude/skills/pastoral-tone` – no rankings or member comparisons; growth language.
- `.claude/skills/privacy-rbac` – members see only their own data; CGLs only their CG;
  enforced server-side.
- `.claude/skills/scoring-domain` – derive everything from an append-only
  activity + verification log; domain values are data.

A design that conflicts with an anchor doc must say so explicitly and flag it
for the product owner / policy owner — the anchor changes first.

## Code map

No code yet. Stack is decided in design 001. Update this section with key
paths (data model, scoring module, auth, dashboards) as they are created.
