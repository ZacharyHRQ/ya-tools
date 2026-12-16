# 020 – Journey map: tap a stage on the road

**Status:** accepted (2026-12-16)
**Originator:** developer · **Product owner:** TBD (developer acting) · **Date:** 2026-12-16
**Touches:** 007 (overall stage), 015 (Library stage pages), 018 (home page)
**Mockup:** [docs/designs/mockups/020-journey-map/index.html](../../docs/designs/mockups/020-journey-map/index.html)

## Problem

The four stages are the backbone of the journey, but on the home page they are
a plain list far down the screen, and what each stage involves sits in the
Library. A member has no single picture of where they are and what is ahead.

## Desired outcome

1. The member sees their journey as an illustrated map: one winding road with
   the four stages along it and their own place marked.
2. Tapping a stage opens that stage: its name and line, then what it looks like
   in every area. All four can be opened at any time; none is locked.
3. On the stage they are working through, the member also sees which areas they
   have reached and can log from there.
4. Their next step is one tap from the map.

## Affected users

Members, and CGLs for their own journey.

## Affected systems

Member home (`journey.html`), Library stage pages (`/library/stages/N`), colour
tokens in `base.html`.

## Constraints

- Stage names, lines and criteria come from the catalogue. The reference image
  shows three stages; the journey has four.
- Progress is derived from the log. No tick box sets a stage directly, and items
  that need confirming count only once the CGL confirms them.
- Stages are points on a road, not ranks. The map shows only the member's own
  place, never anyone else's.
- Giving stays member-only.
- Works with keyboard, screen reader and reduced motion.

## Out of scope

- Changing stage criteria or how the overall stage is worked out.
- A map of the CG or of other members.

## Open questions

All closed by the product owner, 2026-12-16:

1. **Colours:** today's app colours, so the map matches every other screen.
2. **"You're here":** the stage the member is working through, so a new member
   starts on the road at Stage 1.
3. **Home page:** the map replaces the scene at the top and the "Overall stage"
   list. The weekly check-in goes right below it.
4. **Smaller steps:** left out of the first version.

## Acceptance

Accepted 2026-12-16. Design: `docs/designs/020-journey-map.md` (accepted
2026-12-16). Plan: `plan.md`.
