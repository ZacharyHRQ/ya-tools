# Brighton Journey – Domain Definition

**Owner:** Ministry lead / pastor (TBD) · **Status:** draft – populated from source material, awaiting owner sign-off
**Last reviewed:** 2026-11-18
**Sources:** `docs/source/2026-10-27-onedrive/` (see `docs/source/README.md`);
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
| 1 | Growing in Word | Psalm 119:105 *(proposed)* | TBD | **Yes** (gospels read, verses memorised) | No |
| 2 | Membership | Romans 12:5 *(proposed)* | TBD | No | No |
| 3 | Giving | 2 Corinthians 9:7 *(proposed)* | TBD | No | **Yes** *(proposed 2026-11-18)* |
| 4 | Serving | Galatians 5:13 *(proposed)* | TBD | No | No |
| 5 | Mentoring | 2 Timothy 2:2 *(proposed)* | TBD | No | No |
| 6 | Prayer | Colossians 4:2 *(proposed)* | TBD | No | **Yes** |
| 7 | Equipping | Ephesians 4:12 *(proposed)* | TBD | No | **Yes** *(proposed 2026-11-18)* |
| 8 | Missions | Matthew 28:19 *(proposed)* | TBD | No | No |
| 9 | Good Works | Matthew 5:16 *(proposed)* | TBD | No | No |
| 10 | Evangelism | 1 Peter 3:15 *(proposed)* | TBD | No | No |

Meeting notes say Good Works, Prayer and Serving were *added* from the Brighton
Journey. The sources give no verses. Feedback asks that "each category have
verses / purpose explained well".

Verifiable: only Growing in Word needs CGL confirmation (team, 2026-11-17;
closes Q7). Pro-rated: the per-cycle areas in §6.

## 2. Stages

4 stages, the same for every category:

| Stage | Name |
|---|---|
| 1 | Starting out |
| 2 | Growing in devotion |
| 3 | Expanding your reach |
| 4 | Becoming a multiplying disciple |

Criteria to reach each stage (verbatim from the sheet, lightly formatted):

| Category | Stage 1 | Stage 2 | Stage 3 | Stage 4 |
|---|---|---|---|---|
| Growing in Word | Read ≥1 gospel; memorised 2 verses | Read all 4 gospels; memorised 4 verses | 4 gospels + ≥2 library books of the Bible of choice; memorised 6 verses | 4 gospels + ≥3 library books; memorised 8 verses |
| Membership | Yes/no: baptised *(team, 2026-11-17; closes Q3)* | | | |
| Giving | Share of months given since joining: thresholds TBD (**Q5**) | | | |
| Serving | Served in CG and Zone | Served in Zone and Sunday Service | Served in Zone and Sunday Service | Served in Zone and Sunday Service |
| Mentoring | Completed Begin 1 | Begin 1 + ≥1 more Begin module | Begin 1 + 2 other Begin modules | Taught any of the Begin series |
| Prayer | Attended ≥1 PnP | Attended 3 PnP | Attended 8 PnP | Attended 10 PnP |
| Equipping | Attended ≥1 lesson of any Equipping module | Attended ≥3 lessons of any Equipping modules | Attended 100% of ≥1 Equipping module | Attended ≥10 Equipping lessons in the year |
| Missions | Attended Beyond Conference | Attended Beyond Conference (see **Q6**) | Went on 1 missions trip | Went on ≥2 missions trips |
| Good Works | Volunteered for 1 Good Works event | Volunteered for 2 Good Works events | 2 Good Works events **or** 1 BC project | 3 Good Works events **or** 1 BC project |
| Evangelism | Invited 1 friend | Invited 2 friends | Invited 3 friends **or** 1 invitee signed up as CG member | 2 invitees stayed as CG members |

> **Proposed change (2026-11-18, pending owner sign-off), Giving:** Giving has
> **stages again**, from the share of months given since
> `max(join_date, cycle_start)` (team answer to Q-B, 2026-11-17). A member still
> only logs "I gave this month": no amounts, no percentages of income, and no
> CGL confirmation. Thresholds are TBD, e.g. 25% / 50% / 75% / every month
> (**Q5**). This replaces the 2026-10-28 proposal that Giving has no stages.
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

## 4. Pro-rating (Prayer, Giving, Equipping)

> **Proposed (2026-11-18, pending owner sign-off):** pro-rating applies to the
> per-cycle areas: **Prayer** (PnP attended), **Giving** (months given) and
> **Equipping** (lessons attended) (team, 2026-11-17). This replaces the
> 2026-10-28 proposal of Prayer only.

Prayer and Giving were pro-rated in the sheet (highlighted yellow). Targets
scale with the member's active time in the cycle. Candidate formula
(see `work/006-pro-rated-tracking/intent.md`):

```
active_days      = cycle_end − max(join_date, cycle_start)
cycle_days       = cycle_end − cycle_start
pro_rated_target = full_target × active_days / cycle_days
```

- Full targets: the stage criteria in §2 (e.g. Prayer: 1 / 3 / 8 / 10 PnP;
  Equipping: 1 / 3 lessons, 1 full module, 10 lessons; Giving: Q5).
  Whether pro-rating scales the stage thresholds or something else: TBD.
- Measured against elapsed time or the full remaining cycle: TBD.
- Granularity (daily / weekly / monthly): TBD (updates happen monthly – §3).

## 5. Scoring

| Concept | Rule |
|---|---|
| Points | TBD — per activity, per stage reached, or both? Equal weight across categories? |
| Cumulative chart | Running total of points over time, replayed from the activity log. |
| Category % (radar) | TBD — e.g. `current stage ÷ max stage`, or progress within stage? |
| Overall stage | *(Proposed 2026-11-18, team answer to Q-A)* One overall stage per member: the **lowest stage reached in every area** ("growth is holistic"). Shown with the per-area breakdown. Not computable until every area has defined stages (Q1, Q5, Prayer pro-rating). How a yes/no area like Membership counts: **Q11**. Who sees it (member, CGL, both): TBD. |
| Stage decrease | **Yes, for the per-cycle areas** (Prayer, Giving, Equipping), because they restart each cycle (sheet: "Can drop tier (due to giving and prayer)"; Equipping added 2026-11-18). Other areas never drop. |
| Strengths | 2 categories with the highest stage. Tie-break: TBD |
| Areas to grow | 2 categories with the lowest stage (wording proposed 2026-10-27). Tie-break: TBD |
| Group average | *(Proposed 2026-11-18)* CGL only, per area: a box plot of the CG's stages with the CG average marked. Average of stages or of category %: TBD. Include inactive/archived? TBD |
| Shared CG focus | *(Proposed 2026-11-18)* Shown to all CG members in words, no numbers: the areas the CG is "growing together in" (highest group stages) and has "room to grow together in" (lowest). Selection rule, tie-break and minimum group size: TBD. |

## 6. Cycles

- Current cycle: **Jan 2026 – Jan 2027**. At launch, everything is backdated
  to Jan 2026 (sheet). Exact start/end dates: TBD.
- Next cycle starts: Jan 2027 (exact date TBD).
- *(Proposed 2026-11-18, team, 2026-11-17)* **Per cycle** (count fresh each
  cycle, pro-rated): PnP attended, months given, Equipping lessons. **Carry
  over** (count whenever it happened): everything else, including Good Works
  and friends invited.
- Equipping stage 3 ("100% of ≥1 module") when a module spans two cycles: TBD
  (**Q12**).
- Past cycles remain viewable: yes (history is never deleted).

## 7. Worked examples

Add real examples agreed by a CGL. These become the first unit tests.

| Member | Join date | Activity | Expected result |
|---|---|---|---|
| TBD | | | |

## Open questions (for owner / PT)

| # | Question |
|---|---|
| Q1 | 9 or 10 categories? The brief and meeting notes say 9; the sheet has 10. If 9, which one is dropped or merged? |
| Q2 | What is Stage 4? (The notes say "Ask PT: what is tier 4"; the sheet calls it Tier 4 and already has its criteria.) |
| Q3 | ~~Membership: is this a one-step (yes/no) category?~~ **Closed (team, 2026-11-17):** yes/no baptised. Radar scoring: see Q11. |
| Q4 | ~~Serving: which ladder applies?~~ **Closed (team, 2026-11-17):** stage 1 CG and Zone; stages 2–4 Zone and Sunday Service. No Ministry. See Q10. |
| Q5 | **Reopened (2026-11-18):** Giving records only whether a member gave in a month (no amounts), and has stages from the share of months given since joining. What are the four thresholds (e.g. 25% / 50% / 75% / every month)? |
| Q6 | Missions: Stages 1 and 2 are both "Attended Beyond Conference". Does stage 2 mean attended twice? Should Missions be one entry with a Beyond Conference / missions trip choice? |
| Q7 | ~~Which milestones need CGL verification?~~ **Closed (team, 2026-11-17):** only Growing in Word (gospels read, memory verses). |
| Q8 | Where do "Begin" modules belong: Mentoring (sheet) or Word ("Word > Begin" in feedback)? |
| Q9 | Grounding verse and 1–2 line meaning for each category. |
| Q10 | Serving stages 2–4 have the same criteria, so a member goes from stage 1 straight to stage 4. Is that intended, or do stages 3–4 need more? |
| Q11 | Overall stage is the lowest in every area. A member who isn't baptised is then overall stage 1 at most, however far along elsewhere. Is that intended? |
| Q12 | Equipping restarts each cycle. How does stage 3 ("100% of ≥1 module") work when a module spans two cycles? |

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
