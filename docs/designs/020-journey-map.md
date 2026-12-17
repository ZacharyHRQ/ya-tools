# 020 – Journey map

**Status:** accepted 2026-12-16 by the developer as product owner (no Goldfish review, as with the earlier designs; policy owner sign-off pending)
**Intent:** `work/020-journey-map/intent.md` (accepted 2026-12-16)
**Anchors:** domain §2 (stages), §5 "Overall stage" and "You're here"; brief, core capability 3.
**Mockup:** `docs/designs/mockups/020-journey-map/index.html`, "App today" colours.
Where the mockup and this spec differ, this spec wins.

## 1. Decisions

From the product owner (2026-12-16):

| # | Question | Decision |
|---|---|---|
| 1 | Colours | Today's app colours. `base.html` tokens don't change; other screens look the same. |
| 2 | "You're here" | The stage the member is **working through**: one above their overall stage, and Stage 4 once they reach it. A new member is at Stage 1. |
| 3 | Home page | The map replaces the scene at the top and the "Overall stage" list. Weekly check-in sits right below it. |
| 4 | Smaller steps | Left out. The next-step card opens the log form directly. |

Agreed at the go/no-go (product owner, 2026-12-16):

| # | Question | Decision |
|---|---|---|
| A | The stepping-stone trail (one stone per category) | **Kept**, below the check-in. It is the only place that shows each category's next step and verse in one tap. Look again after the team has tried it, since the page now has two roads. |
| B | The two companions walking together | **Drawn into the map.** They walk beside the member at whichever stage they are in, on home and on that stage's page. The "Chapter" names (The Dawn Road…) and the encouragement line go; the Scripture line moves to the stage page. |
| C | A leader looking at a member's journey | No map. They keep today's "Overall stage" list, with its current meaning. |
| D | Where a stage opens | The existing `/library/stages/N` page, with the viewer's own progress added. No new page or tab. |

## 2. Screens

### Home (own journey, every role)

Order: greeting, **map**, stage-up celebration, weekly check-in and quick log,
stepping-stone trail, then everything else as today without "Overall stage".

- One winding road with four pins, Stage 1 nearest and Stage 4 at the flag.
  Each pin and its label are one link to `/library/stages/N`.
- The pin for the stage being worked through is filled and reads "You're here".
  No pin is locked, greyed out or ticked.
- Two companions, Christ and a disciple seen from behind, stand on the road just
  below that pin. They are drawn smaller further up the hill, and labels never
  cover them.
- **Your next step** card at the foot of the map: the category and next step the
  trail already picks as "Next step", linking to its log form. When nothing is
  picked (everything is reached or waiting for a CGL), the card is hidden.
- If there is no overall stage (no staged categories), there is no map.

### Stage page (`/library/stages/N`)

Top: the part of the map around that pin, "Stage N", its name, its line and the
Scripture line. Links: "Back to my map", plus the existing previous/next.

| Stage opened | Shown for each category |
|---|---|
| Already reached, or being worked through | What to expect, "Reached" or not yet, "1 waiting to share with Grace" where it applies (the same words as home), and a Log link if something is still to be logged |
| Further ahead | What to expect only. No empty circles, no count |

- On the stage being worked through: "2 of 8 categories reached so far" with a
  bar. The total counts only categories that decide the overall stage, so
  **Giving and Membership are left out** (domain §5). They are still listed.
- Giving reads "Only you can see this".
- Prayer, Equipping: if this year alone doesn't meet the stage but last year's
  carried stage does, it reads "Reached last year" (domain §6).

## 3. How it is built

- **Landscape:** one static file, `/assets/journey-map.svg`, taken from the
  mockup with today's colours filled in (about 25 KB compressed, cached).
  Home shows all of it; stage pages show a crop through an SVG view fragment.
  It is decorative (`alt=""`). Pins and text are HTML on top, so they scale,
  translate and read aloud.
- **Companions:** a small inline drawing over the landscape, placed from four
  fixed positions. It is decorative. The stage being worked through shows them
  in its top picture; other stages don't.
- **Pins:** an ordered list, Stage 1 to 4, with `aria-current="step"` on the
  current one. Each link is at least 44 px high. Names come from the
  catalogue. Positions are constants beside the artwork.
- **Data:** nothing new is stored. `build_story_and_trail` already works out the
  stage being worked through, the "x of y" count and the next step.
  That logic moves into one function that home and the stage page share, so they
  cannot disagree:

  ```rust
  // journey-core
  pub struct StageProgress { pub walking: u8, pub reached: usize, pub total: usize }
  pub fn stage_progress(catalogue: &Catalogue, carried: &[(String, AreaView)]) -> Option<StageProgress>;
  ```

- **Privacy:** the stage page reads only the signed-in viewer's own entries. It
  takes no person id, so nobody else's progress can be requested. HTML responses
  now send `Cache-Control: no-store`.
- **Movement:** the "Stage N" label moves from pin to page using the
  cross-page transitions already on in `base.html`; browsers without them just
  load the page. Off under reduced motion.
- **Removed:** the storyboard markup and styles, and `two.min.js` (210 KB), which
  only that scene uses. The "Pause scene" button also stops the trail's moving
  badges, so it moves to the trail card as "Pause motion".

## 4. Tests

`journey-core`: `stage_progress` for a new member (Stage 1), one category short,
just reached a stage (moves on to the next), Stage 4 reached, Giving and
Membership left out, and a stage carried across 1 January.

Smoke:
- Home shows four stage links, "You're here" once, and no "Overall stage".
- The companions are on home and on the stage being worked through, not on others.
- A leader viewing a member still sees "Overall stage" and no map.
- A stage ahead shows no count. `/library/stages/5` is still 404.

Playwright:
- Each pin opens its stage by tap and by keyboard, and Back returns to the map.
- At 390×844 the next-step card is visible without scrolling. No sideways
  scrolling at 320 px, and labels don't overlap there or with larger text.
- Two existing tests that expect the old scene and Two.js are updated.

## 5. Risks

- **Logging moves down the page.** Intent 018 put it first. The next-step card
  keeps one way to log on the first screen; the weekly check-in needs a scroll
  on most phones.
- **"You're here" changes meaning** on the member's own page but not on the
  leader's view of them (C), where "Daniel is here" marks the last stage
  reached. The two differ by one stage, which could confuse a 1-on-1.
