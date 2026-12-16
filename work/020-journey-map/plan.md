# Plan – 020 (journey map)

**Status:** approved (2026-12-16)
Design: `docs/designs/020-journey-map.md`. Branch: `feature/020-journey-map`,
from `main`. One PR.

## Order of work

1. **Tests first** (`crates/journey-core/tests/stage_progress.rs`): new member,
   one category short, stage just reached, Stage 4 reached, Giving and
   Membership left out, carried across 1 January. They fail.
2. **Rule** (`journey-core/src/group.rs`): `StageProgress` and
   `stage_progress`, beside `overall_stage`. Replace the two copies of this
   count in `crates/web/src/lib.rs` (overall summary and story) with it.
3. **Artwork** (`crates/web/static/journey-map.svg`): the landscape from the
   mockup with today's colours written in. Serve it at
   `/assets/journey-map.svg`, cached like the other assets.
4. **Home** (`lib.rs`, `views.rs`, `journey.html`): a `JourneyMap` view (pins,
   companions' position, next step) replaces `StoryChapter`.
   - Own journey: map first, then celebration and check-in; no "Overall stage".
   - Someone else's journey: unchanged.
   - Next step: the category the trail already marks "Next step", linking to its
     log form. Hidden when there is none.
   - Check first that the greeting, rhythm pill and Guide link fit on the sky.
5. **Stage page** (`library_stage`, `library_stage.html`): becomes async and
   loads the signed-in viewer's own entries. Adds the top picture, Scripture
   line, "Reached" / "Reached last year" / "Waiting for your CGL" / Log, and the
   count on the stage being worked through. Stages ahead stay as today.
6. **Clean up** (`base.html`, `motion.js`): remove the storyboard styles and
   canvas code and `two.min.js`; move the pause button to the trail card. Keep
   the `.overall` and `.road` styles, which leaders still see.
7. **Tests**: smoke and Playwright as in design §4. Update the two Playwright
   tests and the smoke checks that expect the old scene or "Overall stage" on
   the member's own page.
8. **Check**: `npm run fmt:check`, `blaze check` and `blaze test -p
   journey-core`, `worker-build --release`, `tests/smoke.sh`, Playwright, then
   the `verifier` subagent with screenshots for the PR.
9. **PR to `main`**. Claude doesn't merge or deploy.

## Files

`crates/journey-core/src/{group,lib}.rs` ·
`crates/journey-core/tests/stage_progress.rs` (new) ·
`crates/web/src/{lib,views}.rs` ·
`crates/web/templates/{base,journey,library_stage}.html` ·
`crates/web/static/{journey-map.svg (new),motion.js,two.min.js (removed)}` ·
`tests/smoke.sh` · `tests/ui/specs/{flows,pages}.spec.ts` · `work/README.md`

## No change to

The database, the catalogue, stage criteria, the overall stage, what leaders
see, or any permission.

## Watch for

- The stage page was the same for everyone and now shows personal progress. A
  test signs in as two people and checks neither sees the other's.
- Long names and larger text: labels must not cover the companions or each
  other at 320 px wide.
- The stage count on home and on the stage page must come from the same function.

## Changes made while building

- `missing_activity` (`journey.rs`) was added so a Log link opens the form for
  what is still missing (a verse, if the Gospel is already done).
- The map tests have their own file, `tests/ui/specs/map.spec.ts`. One test logs
  a member through all four stages and checks nothing overlaps at 320 and 390 px.
- On screens under about 360 px, "You're here" sits beside "Stage N", and the
  next-step card grows downwards, so labels never cover the companions.
- `two.min.js` was also checked in `tests/smoke.sh`; that check is gone.
- The verifier found three defects, now fixed and tested: pages were missing
  `Cache-Control: no-store` (they always had been), Log could ask again for
  something waiting for a leader, and Giving could read "Reached last year".
- Waiting items read "1 waiting to share with Grace", the same words as home.
- `docs/product-brief.md` and `docs/domain/brighton-journey.md` changed with the
  intent and wait for policy owner sign-off.
