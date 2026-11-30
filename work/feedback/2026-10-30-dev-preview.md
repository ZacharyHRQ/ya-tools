# Feedback on the dev preview – 2026-10-30

Source: reviewers SG, ZS, Zac and z, comparing **Zac's app (this one)** with
**Bryan's Lovable prototype**. "Zac's layout/design" means this app. Recorded
verbatim, then triaged.

Note: items 4, 6, 7 and 11 mention a "my log" tab, tabs at the top and a CGL
tab. Those exist in the clickable prototype
(`brighton-journey-demo.pages.dev`), not in the Worker app
(`brighton-journey-dev.brighton-journey.workers.dev`), which has one home
screen and a Log button. So the reviewers most likely used the prototype.

| # | Who | Type | Where | Feedback |
|---|---|---|---|---|
| 1 | SG | Change | Intro page | Good to have an intro page similar to what Zac has. Can we change the content to Bryan's instructional guide together with the disclaimer |
| 2 | SG | Change | Intro page | Work on the wording for how to make it feel more welcoming |
| 3 | SG | Like | User dashboard | Good to have some kind of matrix for the person to see an overview |
| 4 | SG | Like | Interface | Keep the different tabs at the top of the screen. Follow Zac's layout because it's easier to see |
| 5 | SG | Like | Log page | Good to keep the drop-down menu for each category; can we just stack them one over another |
| 6 | SG | Like | My log | Good to build in a withdraw function |
| 7 | ZS | Change | My log | Instead of withdrawn, can they directly delete, and the tracker pulls the most recent |
| 8 | SG | Change | Log > Serving | Needs a comprehensive drop-down: CG, CG + Zone, CG + Ministry, or just individual levels |
| 9 | SG | Like | Milestones (Bryan) | Good to have a notes section for people to write their reflections when they update their progress |
| 10 | SG | New idea | – | Can everyone see the CG progress or standing? |
| 11 | SG | Change | CGL tab at top | Is this visible to all members? Can we restrict it to only CGLs |
| 12 | Zac | Change | – | Change tier to stage |
| 13 | z | Like | Log | Good to have some kind of easy update mechanism |
| 14 | z | Like | Matrix / summary | Can we place something like this in the final product if we go with Zac's design |
| 15 | z | New idea | – | Building your own development plan for the month / quarter |
| 16 | z | Change | CG status summary | Can we have a graph that's easier to read (box plot or scatter) |
| 17 | z | New idea | CG status page | A chart to see speed of progress: how fast the CG is growing or which direction it's trending |

## Triage

| Bucket | Items | Notes |
|---|---|---|
| Already done | 6, 12, 13 | Withdraw exists; "stage" is used throughout; logging takes three taps. |
| Explained, no change | 11 | Only CGLs get the CGL view. The "switch person" bar is a dev-preview tool and goes away with login (intent 001). |
| Fits the current design (UI revision of 004) | 1, 2, 3/14, 4, 5, 7, 9 | 7: "Delete" can hide an entry and recalculate, while the log keeps a void event underneath. 9: a reflection note needs a visibility decision. 1 needs Bryan's guide text. |
| Needs the domain owner | 8 | Serving levels are open question Q4. "Ministry" is a new place not in the sheet. |
| Conflicts with an agreed principle | 10 (reframed below), 16 | Showing everyone the CG's standing, or plotting members against each other, contradicts "never compare members" (product brief, decisions 8 and 16–19). Needs product owner and pastor. |
| New intent, later | 15, 17 | 15: personal development plan (the sources' "SMART goals"). 17: a CG trend over time, without individuals, for the CGL only, fits the dashboard intents 007–009 if 10/16 are settled. |

## Bryan's UI (https://yamilestonetrackerdemo.lovable.app/, reviewed 2026-10-30)

A Lovable prototype. Members tick off stage criteria; there is no activity log.

**Worth adopting (needs owner sign-off where it touches the domain doc):**

*   **Grounding verses** for every category. These answer domain Q9.
    *   Word: Psalm 119:105
    *   Membership: Romans 12:5
    *   Giving: 2 Corinthians 9:7
    *   Serving: Galatians 5:13
    *   Mentoring: 2 Timothy 2:2
    *   Prayer: Colossians 4:2
    *   Equipping: Ephesians 4:12
    *   Missions: Matthew 28:19
    *   Good Works: Matthew 5:16
    *   Evangelism: 1 Peter 3:15
*   **Guide page** (feedback #1): "A tool for the journey, not a scoreboard". It
    has a Proverbs 27:17 opening, a how-to list, the four stages, and this
    disclaimer: "Please update honestly. Milestones are markers of growth, not
    measures of worth — God's love for you doesn't change with your tier. Your
    progress is visible to your Cell Group Leader for the purpose of care and
    accountability."
*   **Who each stage describes.** This answers domain Q2 (what is stage 4) and
    the brief's "Member vs Mobs" question: Mobs is a stage, not a role.
    *   Stage 1: baby / new convert
    *   Stage 2: stable member
    *   Stage 3: becoming Mob
    *   Stage 4: Mobs and leader
*   **Notes and memory verses** added when updating progress (feedback #9).

**Conflicts with this app's agreed design:**

*   **The CGL overview compares members.** It shows "CG average by category",
    a count of members per tier, tier chips on member names, a CG-average
    overlay on each member's radar, and "−30 vs avg" on strengths and areas to
    grow. This is the comparison that decisions 8 and 16–19 and the product
    brief's principle 1 rule out.
*   **Overall tier** = "the lowest tier you've fully completed across all
    categories (growth is holistic)". This is a new rule, not in the domain
    doc. It's also a single number per person, which makes comparison easier.
*   **Giving uses the sheet's percentages** (50%, 5–9%). We replaced these with
    months given.
*   **"BA" is defined differently.** Bryan writes "Biblical Accountability";
    our glossary says BA is the next stage after YA. One of them is wrong.

## Follow-up with the developer (2026-10-30)

*   **#16 (box plot or scatter):** the developer will push back and discuss it
    with the team. Not planned.
*   **#10, reframed:** the intent is an overview of the CG as a whole, meaning
    which areas the group is growing in and which it lacks, not anyone's
    standing. Proposed shape for the dashboard intent (008):
    *   Per area, how the group is spread across stages, with no names.
        Clicking through never leads to "who is at stage 1".
    *   "Growing together in" / "Room to grow together": the 2 strongest and
        2 thinnest areas for the group, worded as a shared focus, not a deficit.
    *   No averages per person and no "vs average" against anyone.
    *   Small numbers can point to one person ("1 of 14 not baptised"). Show
        counts below 3 as "a few", or hide them.
    *   This revises decision 17 (stage counts were deferred) and capability 4
        in the product brief, so it needs owner sign-off.

## Feedback against the live app (2026-10-30)

The reviewers used the clickable prototype. This compares each item with the
live Worker app (`brighton-journey-dev.brighton-journey.workers.dev`).

| # | Item | Prototype | Live app now | Status |
|---|---|---|---|---|
| 1–2 | Intro page with guide and disclaimer, welcoming | Disclaimer pop-up on first visit | **Gone**: only a footer line | Worse. Build it (from Bryan's guide). |
| 3, 14 | Overview "matrix" | Area cards | Area cards with stage dots | Still needed: compact grid at the top |
| 4 | Tabs at the top | Tabs: My journey · Log · My log (CGL: To confirm · Members · …) | **No tabs**: one home screen and a Log button | Worse. Bring tabs back. |
| 5 | Drop-down per category, stacked | Category chips, then type chips | Stacked list grouped by area (all open) | Partly done: make each area a collapsible drop-down |
| 6 | Withdraw | On My log | On each area's history page | Done (but there's no My log tab to find it from) |
| 7 | Delete instead of withdraw | Withdraw / Remove | Withdraw / Remove (with reason) | Still needed: one "Delete" (void underneath) |
| 8 | Serving levels | CG / Zone / Sunday Service | Same | Needs the domain owner (Q4) |
| 9 | Reflection notes | None | None | Still needed (decide visibility) |
| 10 | CG overview | None | Member list with last updated | Group overview: dashboard intent (008), needs sign-off |
| 11 | CGL tab visible to members | "Viewing as" picker at the top | Members only get member screens; dev "switch person" bar remains | Done for real use. The dev bar goes with login (001). |
| 12 | Tier → stage | Stage | Stage | Done |
| 13 | Easy update | ~4 taps | 3 taps (Log → activity → Save) | Done |
| 15 | Development plan | None | None | New intent, later |
| 16 | Box plot / scatter | None | None | Developer discussing with team. Not planned. |
| 17 | CG trend over time | None | None | With 10, in intent 008 |
