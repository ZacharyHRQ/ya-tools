# Brighton Journey – Domain Definition

**Owner:** Ministry lead / pastor (TBD) · **Status:** draft – populated from source material, awaiting owner sign-off
**Last reviewed:** 2026-12-13
**Sources:** `docs/source/2026-10-27-onedrive/`, `docs/source/2026-11-17-stage-and-areas/` and
`docs/source/2026-11-30-milestone-library/` (see `docs/source/README.md`);
team answers `work/feedback/2026-11-17-team-answers.md`.
**Precedence:** where sources disagree, `Milestone Library.docx` (2026-11-30) is
the team's latest and wins (product owner, 2026-11-30).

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
| 3 | Giving | Proverbs 3:5–6 | TBD | No | No; **counted per year** *(2026-11-30, §6)* |
| 4 | Serving | Mark 10:45 | TBD | No | No |
| 5 | Mentoring | 2 Timothy 2:2 | TBD | No | No |
| 6 | Prayer | Psalm 37:23–24 | TBD | No | No; **counted per year** *(2026-11-30, §6)* |
| 7 | Equipping | 2 Timothy 3:16–17 | TBD | No | No; **counted per year** *(2026-11-30, §6)* |
| 8 | Missions | Matthew 28:19–20 | TBD | No | No |
| 9 | Good Works | James 2:17 | TBD | No | No |
| 10 | Evangelism | Romans 10:14–15 | TBD | No | No |

Meeting notes say Good Works, Prayer and Serving were *added* from the Brighton
Journey. Grounding verses above come from `docs/source/2026-11-17-stage-and-areas/YA Milestones Stage and areas description.docx` (linking memory verses to their areas, with new verses for the added areas). Feedback also asks that each category's purpose be explained well.

Verifiable: only Growing in Word needs CGL confirmation (team, 2026-11-17;
closes Q7). Since 2026-11-30, Giving, Prayer and Equipping are counted per
year (§6); all other categories count all-time.

## 2. Stages

4 stages, the same for every category (titles and card lines from `Milestone Library.docx`, 2026-11-30):

| Stage | Name | Description |
|---|---|---|
| 1 | Starting Out | Build foundations of faith and take your first steps in following Jesus within the church community! |
| 2 | Growing in Devotion | Deepen your relationship with God, by growing in spiritual habits, and using your gifts to serve others. |
| 3 | Expanding Your Reach | Step out to share your faith, meet needs, and bless people beyond your immediate community. |
| 4 | Becoming a Multiplying Disciple | Help others grow in faith and teach what you have learnt! |

Criteria to reach each stage (from `Milestone Library.docx`, 2026-11-30; the
member-facing "what to expect" wording lives in the catalogue):

| Category | Stage 1 | Stage 2 | Stage 3 | Stage 4 |
|---|---|---|---|---|
| Growing in Word | Read ≥1 gospel; memorised 2 verses | Read all 4 gospels; memorised 4 verses | 4 gospels + ≥2 books from the Library list (§2a); memorised 6 verses | 4 gospels + ≥3 books from the Library list; memorised 8 verses |
| Membership | No requirement | Baptised | Baptised | Baptised |
| Giving | Logged any band this year | Year's average 5–7% (≥ 5) | Year's average 7–9% (≥ 7) *(corrected by the team 2026-12-04)* | Year's average ≥ 10% *(member-only; averaging in §6)* |
| Serving | Served in CG and Zone | Served in Zone and Sunday Service | Served in Zone and Sunday Service | Served in Zone and Sunday Service |
| Mentoring | Completed Begin 1 | Begin 1 + ≥1 more Begin module | Begin 1 + 2 other Begin modules | Taught any of the Begin series |
| Prayer | Attended ≥1 PnP | Attended 3 PnP | Attended 8 PnP | Attended 10 PnP |
| Equipping | Attended ≥1 Equipping lesson | Attended ≥3 Equipping lessons | Completed all lessons of ≥1 Equipping module | Attended ≥10 Equipping lessons |
| Missions | Attended Beyond Conference | Attended Beyond Conference | Went on 1 missions trip | Went on ≥2 missions trips |
| Good Works | Volunteered for 1 Good Works event | Volunteered for 2 Good Works events | 3 Good Works events **or** 1 BC project | 3 Good Works events **or** 1 BC project |
| Evangelism | Invited 1 friend | Invited 2 friends | Invited 3 friends **and** 1 invited friend joined a CG *(anonymous)* | 2 invited friends stayed as CG members *(anonymous)* |

Identical neighbouring stages (Serving 2–4, Missions 1–2, Good
Works 3–4, Membership 2–4) mean meeting the lower one also meets the higher.

### 2a. Library list and memory verses (2026-11-30)

- **Books to read:** the four Gospels (Matthew, Mark, Luke, John), then the
  **Library list**: Proverbs, Exodus, Joshua, Acts, Romans. Stage 3 needs ≥2
  and Stage 4 ≥3 books from the Library list. Books logged before 2026-11-30
  as free text keep counting (append-only log).
- **Memory verses (Library):** Growing in Word — Psalm 119:105; Membership —
  Hebrews 10:24–25; Prayer — Psalm 37:23–24; Serving — Mark 10:45; Mentoring —
  2 Timothy 2:2; Good Works — James 2:17; Giving — Proverbs 3:5–6;
  **Graduation** — Psalm 23:6 ("Surely your goodness and love will follow me
  all the days of my life, and I will dwell in the house of the Lord
  forever."). Equipping, Missions and Evangelism keep their grounding verses
  in §1 but have no Library memory verse.
- Psalm 119:105 reads "Your word is a lamp to my feet and a light to my path."
  everywhere, the quiz included.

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
- Items logged by a **Super Admin / Zone Leader** (`source = 'admin'`), or by a CGL on behalf of a member (`source = 'cgl'`), count immediately.
- A **CGL's own verifiable milestones** (logged for themselves with `source = 'member'`) wait for the Zone Leader / Super Admin (Huiting) to confirm.
- Pending, withdrawn and voided items count toward nothing: not points, stages or %.
- Only Growing in Word (gospels read, memory verses) needs confirming (team,
  2026-11-17; closes Q7).
- How a "Let's chat" item ends (CGL soft-close, expiry, or never): TBD.

Review cadence (sheet): members update **monthly at the CG meeting (Works
segment)**; **CG review** at the Mob meeting; **Zone review twice a year (May
and Dec)**.

## 4. Pro-rating *(dropped 2026-11-27)*

Pro-rating (join-date scaling) stays dropped. Since 2026-11-30, Giving,
Prayer and Equipping count entries within the year (§6), with fixed stage
criteria from §2.

## 5. Scoring

| Concept | Rule |
|---|---|
| Points | **Skipped (2026-11-27)** — Overall stage, per-member radar, and CGL trend track growth without a numerical score. |
| Cumulative chart | **Skipped (2026-11-27)** — Replaced by the per-member radar (009) and CGL trend (013). |
| Category % (radar) | `stage ÷ defined_stages`. Member-only Giving is excluded when viewed by a CGL. Membership is staged since 2026-11-30, so it no longer uses the yes/no `100%` / `0%` rule. |
| Overall stage | *(Proposed 2026-11-18, updated 2026-11-27)* One overall stage per member: the **lowest stage reached across shared staged categories** ("growth is holistic"; member-only Giving and Membership are excluded; Membership stays excluded now that it is staged, so unbaptised members aren't held at Stage 1 everywhere, product owner 2026-11-30). Shown with the per-category breakdown. |
| "You're here" (journey map) | *(Added 2026-12-16)* The stage the member is **working through**: overall stage + 1, or Stage 4 once reached. Member's own view only; it doesn't change the Overall stage. |
| Stage decrease | **Per-year areas only** *(2026-11-30)*: Giving, Prayer and Equipping restart on 1 January (§6). For Overall stage, Prayer and Equipping use the higher of this year's and last year's stage. All other areas never decrease. |
| Strengths | Up to 2 staged categories with the highest stage % (tie-break: catalogue order; hidden until ≥ 3 shared staged categories have started or when all staged categories are level). |
| Areas to grow | Up to 2 staged categories with the lowest stage % (tie-break: catalogue order, never picking member-only Giving on a tie-break; never overlaps Strengths; hidden until ≥ 3 shared staged categories have started or when level). |
| Personal rhythm & badges | *(Added 2026-12-13)* 100% derived from the append-only log, member-only: weekly engagement rhythm (active weeks bucketed Monday–Sunday with Monday grace so a new week never zeroes out a faithful week), 4-week rhythm dots, stage-up celebrations (categories moved up in the past 7 days), and personal milestone badges. |
| Leader engagement rate | *(Added 2026-12-13)* CGL & Zone Leader only: share of active members with ≥ 1 `submitted` entry in the trailing 30 days, plus which members have had no submission in 30 days to guide pastoral check-ins. |
| Group average | *(Proposed 2026-11-18)* CGL & Zone Leader, per area: a box plot of the CG's stages with the CG average marked. Average of stages or of category %: TBD. Include inactive/archived? Active members only. |
| Shared CG focus | *(Proposed 2026-11-18)* Shown to all CG members in words, no numbers: the areas the CG is "growing together in" (highest group stages) and has "room to grow together in" (lowest). Selection rule, tie-break and minimum group size: TBD. |

## 6. Per-year areas *(reinstated 2026-11-30)*

`Milestone Library.docx` words Giving ("an average … during the year"),
Prayer ("during the year") and Equipping Stage 4 ("during the year") per year.
The product owner chose to follow it (2026-11-30), which reverses the
2026-11-27 all-time decision for these three areas:

- Stages in Giving, Prayer and Equipping count only entries dated within the
  current year. Every other area keeps counting all-time.
- The whole area is per year, not only the stages whose wording says so.
- No pro-rating by join date.
- **The year** is the calendar year, 1 January to 31 December, in the
  church's time zone. A member who joins mid-year meets the same criteria
  (Q13).
- **Giving average** (Q14): members keep logging a band. Bands follow the
  rubric (2026-12-04): `<5% of income` = 2.5, `5–7% of income` = 6,
  `7–9% of income` = 8, `≥10% of income` = 10 (catalogue data). The year's
  average is the mean of the member's Giving entries that year. Stage: any
  entry → Stage 1; average ≥ 5 → Stage 2; ≥ 7 → Stage 3; ≥ 10 → Stage 4.
  Entries logged in the old `5–9% of income` band (dev data only) have no
  score: they still meet Stage 1 but are left out of the average.
  Between 9% and 10% there is no band: **TBD (Q16)**.
- **Past years** (Q15): members can view their stages in these three areas
  for earlier years. Giving stays member-only.
- **Overall stage across the new year:** for Prayer and Equipping, Overall
  stage uses the **higher** of this year's and last year's stage, so nobody
  drops on 1 January and logging early in the year never lowers it. A
  member's Overall stage falls only after a full calendar year without
  reaching that stage again. Area pages show the current year.

Historical cycle notes are kept in `work/006-pro-rated-tracking/`. Design
work: intent 016.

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
| Q3 | ~~Membership: is this a one-step (yes/no) category?~~ **Closed (team, 2026-11-17):** yes/no baptised. **Superseded 2026-11-30:** staged (Stage 1 no requirement, Stages 2–4 baptised). |
| Q4 | ~~Serving: which ladder applies?~~ **Closed (team, 2026-11-17):** stage 1 CG and Zone; stages 2–4 Zone and Sunday Service. No Ministry. See Q10. |
| Q5 | **Closed (2026-11-27):** Giving uses percentage-of-income bands (`<5% of income`, `5–9% of income`, `≥10% of income`), kept member-only (`giving_visible_to_cgl = false`), with 4 stages in §2. |
| Q6 | **Closed for now (2026-11-27):** Missions Stages 1–2 remain single `Beyond Conference` until a finer rubric is supplied later. |
| Q7 | ~~Which milestones need CGL verification?~~ **Closed (team, 2026-11-17):** only Growing in Word (gospels read, memory verses). |
| Q8 | **Closed (2026-11-27):** "Begin" modules remain in **Mentoring**. |
| Q9 | Grounding verses are now supplied by `YA Milestones Stage and areas description.docx`; 1–2 line meaning for each category still TBD. |
| Q10 | **Closed (2026-11-27):** Serving Stages 2–4 remain Zone + Sunday Service per the 2026-11-17 team decision. |
| Q11 | **Closed (2026-11-27):** Membership (yes/no baptised) stays excluded from Overall Stage so unbaptised members are not capped across all categories. |
| Q12 | **Closed (2026-11-27):** Cycles were dropped; Equipping Stages 3–4 use `Completed an Equipping module` (Stage 3) and 10 lessons (Stage 4). |
| Q13 | **Closed (2026-11-30):** calendar year, Jan–Dec; mid-year joiners meet the same criteria. ~~What is "the year" for Giving, Prayer and Equipping: the calendar year (Jan–Dec), the church's year, or something else? Does a member who joins mid-year get the full criteria?~~ *(Opened 2026-11-30.)* |
| Q14 | **Closed (2026-11-30):** keep bands; average the band values (2.5 / 7 / 10) over the year. ~~Giving "average … during the year": members log one band per entry. Is the year's band the most frequent, the latest, the lowest, or a mean of the bands?~~ *(Opened 2026-11-30.)* |
| Q16 | Giving bands follow the rubric (`5–7%`, `7–9%`, `≥10%`): which band does someone giving between 9% and 10% pick? And does 7% belong to `5–7%` or `7–9%`? *(Opened 2026-12-04.)* |
| Q15 | **Closed (2026-11-30):** yes, members can view past years' stages. ~~Once a year ends, do members see their past year's Giving, Prayer and Equipping stages?~~ *(Opened 2026-11-30.)* |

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
| 2026-11-30 | **From `Milestone Library.docx` (team's latest; product owner chose to follow it):** stage names and lines (Starting Out, Growing in Devotion, Stage 4 line); Membership staged (S1 no requirement, S2–4 baptised), still out of overall stage; Giving S2 = 5–9%+ ("3 times" dropped), S3 = 5–9%+ (source "5–7%" treated as typo); Good Works S3 = 3 events or BC project; Evangelism S3 = invite 3 **and** 1 joined; Library list of 5 books; Library memory verses + Graduation (Psalm 23:6); Psalm 119:105 wording; Giving, Prayer and Equipping counted per year again (§6, Q13–Q15). Intent 015, 016. | Developer as product owner (pending ministry sign-off) |
| 2026-11-30 | Closed Q13 (calendar year), Q14 (average of band values 2.5 / 7 / 10), Q15 (past years visible); Overall stage uses the higher of this and last year's stage for Prayer and Equipping. Intent 016. | Developer as product owner (pending ministry sign-off) |
| 2026-12-04 | **From the team:** Giving Stage 2 = 5–7%, Stage 3 = 7–9% (replaces the 2026-11-30 "typo" reading). Bands now `<5%`, `5–7%`, `7–9%`, `≥10%` scored 2.5 / 6 / 8 / 10; Stage 2 average ≥ 5, Stage 3 ≥ 7, Stage 4 ≥ 10. Q16 opened. | Developer as product owner (pending ministry sign-off) |
| 2026-12-13 | **Accepted (intents 001, 017, 018):** Magic-link email auth via Cloudflare Email Routing; Super Admin / Zone Leader (Huiting) oversees all YA CGs (one CG at a time), verifies CGLs' own milestones, and manages accounts/CGs (Giving & private reflections remain private); `SNAPSHOT_MIN_STARTED = 3` threshold for insights & radar (never picking Giving on tie-break); derived personal weekly rhythm, milestone badges, stage-up celebration, and 30-day CG/zone engagement rate. | Product owner (2026-12-13) |
| 2026-12-16 | "You're here" on the member's journey map is the stage being worked through (§5). Overall stage unchanged. Intent 020. | Product owner (2026-12-16; pending policy owner sign-off) |
