---
name: intent-template
description: Use when someone brings a new idea, feature request, bug, or feedback for the app, or asks to create or draft an intent.md, or when an /egm-brainstorm concepts_brief.md is finalized and needs saving as an intent.
---

# Capturing an intent

Two routes into the same artifact:

- **Big or fuzzy idea** → run `/egm-brainstorm` first. When `concepts_brief.md`
  is finalized, continue from step 3 using it as the source.
- **Small, clear idea** → interview directly (steps 1–2).

1. Read `docs/product-brief.md` and `docs/domain/brighton-journey.md` first.
   If the idea contradicts either, say so — the anchor doc must change first.
2. Ask scoping questions, a few at a time, until you can fill the template:
   - What problem does this solve, and for whom (member, CGL, admin)?
   - What does "done" look like from that person's point of view?
   - What must not change (privacy, tone, existing scores)?
   - What is explicitly out of scope?
3. Pick the next free number in `work/README.md`; create `work/NNN-slug/intent.md`
   using the template in `work/README.md`. Status: `draft`.
4. Put anything unresolved under **Open questions** — never guess an answer.
   Flag tone/privacy concerns for the policy owner.
5. Add a row to the index in `work/README.md` and to `docs/designs/SITEMAP.md`.
6. Stop. Do not run `/egm-draft` until the product owner accepts the intent.
   When drafting, save to `docs/designs/NNN-slug.md`.
