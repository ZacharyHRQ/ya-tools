# Brighton Journey – Domain Definition

**Owner:** Ministry lead / pastor (TBD) · **Status:** draft – populated from source material, awaiting owner sign-off
**Last reviewed:** 2026-11-27
**Sources:** `docs/source/2026-10-27-onedrive/` and `docs/source/2026-11-17-stage-and-areas/` (see `docs/source/README.md`);
team answers `work/feedback/2026-11-17-team-answers.md`

> Single source of truth for the business logic: categories, stages, milestones,
> verification, pro-rating, and scoring. Code, specs, and the `scoring-domain`
> skill follow this file. Values here become seed data — nothing is hard-coded.
>
> Claude: never fill a TBD with a guess. Ask, or leave it TBD.
> Values below are transcribed from the sources; **Q-n** marks open questions.

## 1. Categories

From `YA Milestones.xlsx`, which has **10** categories. The brief says **9**.
See **Q1**.

| # | Category | Grounding verse | Meaning (1–2 lines) | Verifiable? | Pro-rated? |
|---|---|---|---|---|---|
| 1 | Growing in Word | Psalm 119:105 | TBD | **Yes** (gospels read, verses memorised) | No |
| 2 | Membership | Hebrews 10:24–25 | TBD | No | No |
| 3 | Giving | Proverbs 3:5–6 | TBD | No | No *(cycles dropped 2026-11-27)* |
| 4 | Serving | Mark 10:45 | TBD | No | No |
| 5 | Mentoring | 2 Timothy 2:2 | TBD | No | No |
| 6 | Prayer | Psalm 37:23–24 | TBD | No | No *(cycles dropped 2026-11-27)* |
| 7 | Equipping | 2 Timothy 3:16–17 | TBD | No | No *(cycles dropped 2026-11-27)* |
| 8 | Missions | Matthew 28:19–20 | TBD | No | No |
| 9 | Good Works | James 2:17 | TBD | No | No |
| 10 | Evangelism | Romans 10:14–15 | TBD | No | No |

Meeting notes say Good Works, Prayer and Serving were *added* from the Brighton
Journey. Grounding verses above come from `docs/source/2026-11-17-stage-and-areas/YA Milestones Stage and areas description.docx` (linking memory verses to their areas, with new verses for the added areas). Feedback also asks that each category's purpose be explained well.

Verifiable: only Growing in Word needs CGL confirmation (team, 2026-11-17;
closes Q7). Cycles and pro-rating were dropped on 2026-11-27; all categories
count all-time.

## 2. Stages

4 stages, the same for every category (titles and descriptions from `YA Milestones Stage and areas description.docx`):

| Stage | Name | Description |
|---|---|---|
| 1 | Getting Started | Build foundations of faith and take your first steps in following Jesus within the church community. |
| 2 | Growing in Devotion and Service | Deepen your relationship with God, by growing in spiritual habits, and using your gifts to serve others. |
| 3 | Expanding Your Reach | Step out to share your faith, meet needs, and bless people beyond your immediate community. |
| 4 | Becoming a Multiplying Disciple | Help others follow Jesus and equip them to disciple others too. |

Criteria to reach each stage (verbatim from the sheet, lightly formatted):

| Category | Stage 1 | Stage 2 | Stage 3 | Stage 4 |
|---|---|---|---|---|
| Growing in Word | Read ≥1 gospel; memorised 2 verses | Read all 4 gospels; memorised 4 verses | 4 gospels + ≥2 library books of the Bible of choice; memorised 6 verses | 4 gospels + ≥3 library books; memorised 8 verses |
| Membership | Yes/no: baptised *(team, 2026-11-17; closes Q3)* | | | |
| Giving | Logged any band (`<5% of income`) | Give 3 times or `5–9% of income` | `5–9% of income` | `≥10% of income` *(2026-11-27; member-only)* |
| Serving | Served in CG and Zone | Served in Zone and Sunday Service | Served in Zone and Sunday Service | Served in Zone and Sunday Service |
| Mentoring | Completed Begin 1 | Begin 1 + ≥1 more Begin module | Begin 1 + 2 other Begin modules | Taught any of the Begin series |
| Prayer | Attended ≥1 PnP | Attended 3 PnP | Attended 8 PnP | Attended 10 PnP |
| Equipping | Attended ≥1 lesson of any Equipping module | Attended ≥3 lessons of any Equipping modules | Completed ≥1 Equipping module | Attended ≥10 Equipping lessons |
| Missions | Attended Beyond Conference | Attended Beyond Conference *(rubric TBD)* | Went on 1 missions trip | Went on ≥2 missions trips |
| Good Works | Volunteered for 1 Good Works event | Volunteered for 2 Good Works events | 2 Good Works events **or** 1 BC project | 3 Good Works events **or** 1 BC project |
| Evangelism | Invited 1 friend | Invited 2 friends | Invited 3 friends **or** 1 invited friend joined a CG *(anonymous)* | 2 invited friends stayed as CG members *(anonymous)* |

> **Updated (2026-11-27, from 2026-11-27 product feedback):** Giving now uses
> percentage-of-income bands (`<5% of income`, `5–9% of income`, `≥10% of
> income`), kept member-only (`giving_visible_to_cgl = false`) with 4 stages
> (Stage 1: any band; Stage 2: 3 entries or `5–9%`; Stage 3: `5–9%`; Stage 4:
> `≥10%`), without CGL confirmation. Replaced the 2026-11-18 monthly share
> proposal.
> The sheet's original criteria were:
> Stage 1 "Started to give to Missions, General, Building"; Stage 2 "Reached 25%
> giving in a year"; Stage 3 "Reached 50% giving to General, Building; ≥5–9%";
> Stage 4 "Monthly giving; ≥10%". Source: `docs/designs/004-activity-log.md`.

Stage criteria are built from five rule kinds, so they stay data:
`count` (n entries of a type), `distinct` (n different values, e.g. 4
different gospels), `has` (yes/no, e.g. baptised), `all_of` and `one_of`. A
member's stage is the highest stage whose condition, and every lower one, is
met. A stage with no condition yet is "still being defined".

Other notes from the sources:
- "Begin 1 – YF graduates and New friends have to be done in CG."
- Serving (team, 2026-11-17; closes Q4): there is no Ministry and no "leading
  a ministry team". Stage 1 is CG and Zone; stages 2–4 are Zone and Sunday
  Service, as in the sheet. Since stages 2–4 have the same criteria, meeting
  stage 2 also meets stages 3 and 4 (**Q10**).
- Missions (team, 2026-11-17): logged with how many times the member
  attended. The count is derived from one entry per attendance, never stored
  as an editable number.

## 3. Verification

> **Proposed change (2026-10-27, pending owner sign-off):** no hard reject.
> Source: `work/004-activity-log-and-confirmation/intent.md`. The previous
> model was `pending` → `approved` | `rejected` (with optional CGL note).

- A milestone flagged "needs confirming" counts **only** after a CGL confirms it.
  The flag is data per milestone, and each logged item stores the flag's value
  at the time it was logged.
- Item history is a sequence of events. Its state is worked out by replaying them:
  - `submitted`: the member logged it. Pending if it needs confirming.
  - `confirmed`: the CGL confirmed it ("Confirmed with [CGL]"). It now counts.
  - `chat_requested(note)`: the CGL tapped "Let's chat". It stays pending, and the conversation happens in person.
  - `withdrawn`: the member withdrew their own pending item.
  - `voided(by, reason)`: cancels an earlier item, including a mistaken confirm. A correction is a void plus a new entry.
- There is **no rejected state**. The app never tells a member their activity was rejected.
- Items logged by a CGL, for a member or for themselves, count immediately.
- Pending, withdrawn and voided items count toward nothing: not points, stages or %.
- Only Growing in Word (gospels read, memory verses) needs confirming (team,
  2026-11-17; closes Q7).
- How a "Let's chat" item ends (CGL soft-close, expiry, or never): TBD.

Review cadence (sheet): members update **monthly at the CG meeting (Works
segment)**; **CG review** at the Mob meeting; **Zone review twice a year (May
and Dec)**.

## 4. Pro-rating *(dropped 2026-11-27)*

Cycles and pro-rating were dropped on 2026-11-27. Prayer (1 / 3 / 8 / 10 PnP),
Giving (income bands), and Equipping count all-time entries using fixed stage
criteria in §2, with no join-date scaling.

## 5. Scoring

| Concept | Rule |
|---|---|
| Points | **Skipped (2026-11-27)** — Overall stage, per-member radar, and CGL trend track growth without a numerical score. |
| Cumulative chart | **Skipped (2026-11-27)** — Replaced by the per-member radar (009) and CGL trend (013). |
| Category % (radar) | `stage ÷ defined_stages` (or `100%` / `0%` for yes/no categories). Member-only Giving is excluded when viewed by a CGL. |
| Overall stage | *(Proposed 2026-11-18, updated 2026-11-27)* One overall stage per member: the **lowest stage reached across shared staged categories** ("growth is holistic"; member-only Giving and yes/no Membership are excluded). Shown with the per-category breakdown. |
| Stage decrease | **No** *(cycles dropped 2026-11-27)*. |
| Strengths | Up to 2 staged categories with the highest stage % (tie-break: catalogue order; hidden when all staged categories are level). |
| Areas to grow | Up to 2 staged categories with the lowest stage % (tie-break: catalogue order; never overlaps Strengths; hidden when level). |
| Group average | *(Proposed 2026-11-18)* CGL only, per area: a box plot of the CG's stages with the CG average marked. Average of stages or of category %: TBD. Include inactive/archived? TBD |
| Shared CG focus | *(Proposed 2026-11-18)* Shown to all CG members in words, no numbers: the areas the CG is "growing together in" (highest group stages) and has "room to grow together in" (lowest). Selection rule, tie-break and minimum group size: TBD. |

## 6. Cycles *(dropped 2026-11-27)*

Cycles were dropped on 2026-11-27: all categories count all-time entries
whenever they occurred, with no annual reset. Historical cycle notes are kept
in `work/006-pro-rated-tracking/`.

## 7. Worked examples

Add real examples agreed by a CGL. These become the first unit tests.

| Member | Join date | Activity | Expected result |
|---|---|---|---|
| TBD | | | |

## Open questions (for owner / PT)

| # | Question |
|---|---|
| Q1 | **Closed (2026-11-27):** Keep all **10** categories. |
| Q2 | **Closed (2026-11-27):** Stage 4 title and description supplied by `YA Milestones Stage and areas description.docx` ("Becoming a Multiplying Disciple"). |
| Q3 | ~~Membership: is this a one-step (yes/no) category?~~ **Closed (team, 2026-11-17):** yes/no baptised. Radar scoring: see Q11. |
| Q4 | ~~Serving: which ladder applies?~~ **Closed (team, 2026-11-17):** stage 1 CG and Zone; stages 2–4 Zone and Sunday Service. No Ministry. See Q10. |
| Q5 | **Closed (2026-11-27):** Giving uses percentage-of-income bands (`<5% of income`, `5–9% of income`, `≥10% of income`), kept member-only (`giving_visible_to_cgl = false`), with 4 stages in §2. |
| Q6 | **Closed for now (2026-11-27):** Missions Stages 1–2 remain single `Beyond Conference` until a finer rubric is supplied later. |
| Q7 | ~~Which milestones need CGL verification?~~ **Closed (team, 2026-11-17):** only Growing in Word (gospels read, memory verses). |
| Q8 | **Closed (2026-11-27):** "Begin" modules remain in **Mentoring**. |
| Q9 | Grounding verses are now supplied by `YA Milestones Stage and areas description.docx`; 1–2 line meaning for each category still TBD. |
| Q10 | **Closed (2026-11-27):** Serving Stages 2–4 remain Zone + Sunday Service per the 2026-11-17 team decision. |
| Q11 | **Closed (2026-11-27):** Membership (yes/no baptised) stays excluded from Overall Stage so unbaptised members are not capped across all categories. |
| Q12 | **Closed (2026-11-27):** Cycles were dropped; Equipping Stages 3–4 use `Completed an Equipping module` (Stage 3) and 10 lessons (Stage 4). |

## Change log

| Date | Change | Approved by |
|---|---|---|
| 2026-10-26 | Skeleton created from product brief | — |
| 2026-10-27 | Categories, stage names, stage criteria, pro-rating flags, stage drop, cycle and cadence transcribed from `docs/source/2026-10-27-onedrive/`; open questions Q1–Q9 added | — (pending owner) |
| 2026-10-27 | **Proposed:** "tier" renamed to "stage" everywhere (a stage is a point on a road, not a rank). Source files keep "tier". Proposed by the developer | — (pending owner) |
| 2026-10-27 | **Proposed:** §3 replaced approve/reject with no-hard-reject event states (submitted, confirmed, chat_requested, withdrawn, voided); confirmation flag stored per item at log time. From intent 004 | — (pending owner) |
| 2026-10-28 | **Proposed:** Giving has no stages: logged as months given, no amounts or percentages, not pro-rated, not confirmed; Q5 closed. Pro-rating and stage drop apply to Prayer only. Stage rule kinds documented in §2. "Areas to improve" → "areas to grow". From design 004 | — (pending owner) |
| 2026-10-30 | **Proposed:** grounding verses for all 10 categories, taken from Bryan's prototype (Q9). | — (pending owner) |
| 2026-11-18 | **From team answers (2026-11-17):** only Growing in Word is verified (Q7 closed); Membership is yes/no baptised (Q3 closed); Serving ladder confirmed (Q4 closed). **Proposed:** Giving has stages again from share of months given (Q5 reopened); Prayer, Giving and Equipping are per-cycle and pro-rated, everything else carries over; overall stage = lowest stage in every area; CGL box plot with CG average; shared CG focus for members; Missions count derived from entries. New Q10–Q12. Drift list: `work/feedback/2026-11-17-drift.md` | — (pending owner) |
| 2026-11-26 | Grounding verses for all 10 areas and stage titles/descriptions updated from `docs/source/2026-11-17-stage-and-areas/YA Milestones Stage and areas description.docx` (Q9 verses updated). | — (pending owner) |
| 2026-11-27 | Cycles and pro-rating dropped (all-time tracking, Prayer 1/3/8/10 PnP stages enabled); Giving updated to percentage-of-income bands (`<5%`, `5–9%`, `≥10%`, member-only, 4 stages; Q5 closed); Quiz verses seeded. | — (pending owner) |
| 2026-11-27 | Closed Q1 (10 categories), Q2, Q6, Q8, Q10, Q11, Q12; defined Equipping 3–4 (`equipping_module`, 10 lessons) and Evangelism 3–4 (anonymous `invitee_joined`); defined 009 radar & insights rules and skipped points/cumulative chart in §5. | — (pending owner) |
