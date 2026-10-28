# Brighton Journey – Domain Definition

**Owner:** Ministry lead / pastor (TBD) · **Status:** draft – populated from source material, awaiting owner sign-off
**Last reviewed:** 2026-10-27
**Sources:** `docs/source/2026-10-27-onedrive/` (see `docs/source/README.md`)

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
| 1 | Growing in Word | TBD | TBD | **Yes** (gospels read, verses memorised – per brief) | |
| 2 | Membership | TBD | TBD | TBD | |
| 3 | Giving | TBD | TBD | TBD | **Yes** |
| 4 | Serving | TBD | TBD | TBD | |
| 5 | Mentoring | TBD | TBD | TBD | |
| 6 | Prayer | TBD | TBD | TBD | **Yes** |
| 7 | Equipping | TBD | TBD | TBD | |
| 8 | Missions | TBD | TBD | TBD | |
| 9 | Good Works | TBD | TBD | TBD | |
| 10 | Evangelism | TBD | TBD | TBD | |

Meeting notes say Good Works, Prayer and Serving were *added* from the Brighton
Journey. The sources give no verses. Feedback asks that "each category have
verses / purpose explained well".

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
| Membership | "No" | Baptised | Baptised | Baptised |
| Giving | Started to give to Missions, General, Building | Reached 25% giving in a year to Missions, General, Building | Reached 50% giving to General, Building; ≥5–9% | Monthly giving to Missions, General, Building; ≥10% |
| Serving | Served in CG and Zone | Served in Zone and Sunday Service | Served in Zone and Sunday Service | Served in Zone and Sunday Service |
| Mentoring | Completed Begin 1 | Begin 1 + ≥1 more Begin module | Begin 1 + 2 other Begin modules | Taught any of the Begin series |
| Prayer | Attended ≥1 PnP | Attended 3 PnP | Attended 8 PnP | Attended 10 PnP |
| Equipping | Attended ≥1 lesson of any Equipping module | Attended ≥3 lessons of any Equipping modules | Attended 100% of ≥1 Equipping module | Attended ≥10 Equipping lessons in the year |
| Missions | Attended Beyond Conference | Attended Beyond Conference | Went on 1 missions trip | Went on ≥2 missions trips |
| Good Works | Volunteered for 1 Good Works event | Volunteered for 2 Good Works events | 2 Good Works events **or** 1 BC project | 3 Good Works events **or** 1 BC project |
| Evangelism | Invited 1 friend | Invited 2 friends | Invited 3 friends **or** 1 invitee signed up as CG member | 2 invitees stayed as CG members |

Other notes from the sources:
- "Begin 1 – YF graduates and New friends have to be done in CG."
- Serving (meeting notes): Starter level – CG; Intermediate – Zone and CG;
  Advanced – Church and Zone. This differs from the sheet. See **Q4**.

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
- Which milestones beyond gospels and memory verses need confirming: TBD (**Q7**).
- How a "Let's chat" item ends (CGL soft-close, expiry, or never): TBD.

Review cadence (sheet): members update **monthly at the CG meeting (Works
segment)**; **CG review** at the Mob meeting; **Zone review twice a year (May
and Dec)**.

## 4. Pro-rating (giving & prayer)

Giving and Prayer are pro-rated (highlighted yellow in the sheet). Targets
scale with the member's active time in the cycle. Candidate formula
(see `work/006-pro-rated-tracking/intent.md`):

```
active_days      = cycle_end − max(join_date, cycle_start)
cycle_days       = cycle_end − cycle_start
pro_rated_target = full_target × active_days / cycle_days
```

- Full targets: the stage criteria in §2 (e.g. Prayer: 1 / 3 / 8 / 10 PnP).
  Whether pro-rating scales the stage thresholds or something else: TBD.
- Giving measures named in the sheet: **regularity**, **growth in giving**,
  **tithe absolute percentage**. Meaning of "25% / 50% giving" is TBD (**Q5**).
  Amounts and percentages need policy owner review.
- Measured against elapsed time or the full remaining cycle: TBD.
- Granularity (daily / weekly / monthly): TBD (updates happen monthly – §3).

## 5. Scoring

| Concept | Rule |
|---|---|
| Points | TBD — per activity, per stage reached, or both? Equal weight across categories? |
| Cumulative chart | Running total of points over time, replayed from the activity log. |
| Category % (radar) | TBD — e.g. `current stage ÷ max stage`, or progress within stage? |
| Stage decrease | **Yes, for Giving and Prayer** ("Can drop tier (due to giving and prayer)"). Other categories: TBD. |
| Strengths | 2 categories with the highest stage. Tie-break: TBD |
| Areas to improve | 2 categories with the lowest stage. Tie-break: TBD |
| Group average | Mean category % across a CG's members. Include inactive/archived? TBD |

## 6. Cycles

- Current cycle: **Jan 2026 – Jan 2027**. At launch, everything is backdated
  to Jan 2026 (sheet). Exact start/end dates: TBD.
- Next cycle starts: Jan 2027 (exact date TBD).
- Does progress carry over between cycles, or reset? TBD.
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
| Q3 | Membership: Stage 1 is "No" and Stages 2–4 are all "Baptised". Is this a one-step (yes/no) category? How is it scored on the radar? |
| Q4 | Serving: Stages 2–4 are identical in the sheet, and the meeting notes give a different CG → Zone → Church ladder. Which applies? |
| Q5 | Giving: what is "25% / 50% giving" (share of months given? share of a target?), and what does "≥5–9% / ≥10%" refer to (tithe % of income)? Does the app record amounts or only yes/no? |
| Q6 | Missions: Stages 1 and 2 are both "Attended Beyond Conference". Is that intended? |
| Q7 | Which milestones need CGL verification besides gospels and memory verses (e.g. baptism, missions trips, Begin modules)? |
| Q8 | Where do "Begin" modules belong: Mentoring (sheet) or Word ("Word > Begin" in feedback)? |
| Q9 | Grounding verse and 1–2 line meaning for each category. |

## Change log

| Date | Change | Approved by |
|---|---|---|
| 2026-10-26 | Skeleton created from product brief | — |
| 2026-10-27 | Categories, stage names, stage criteria, pro-rating flags, stage drop, cycle and cadence transcribed from `docs/source/2026-10-27-onedrive/`; open questions Q1–Q9 added | — (pending owner) |
| 2026-10-27 | **Proposed:** "tier" renamed to "stage" everywhere (a stage is a point on a road, not a rank). Source files keep "tier". Proposed by the developer | — (pending owner) |
| 2026-10-27 | **Proposed:** §3 replaced approve/reject with no-hard-reject event states (submitted, confirmed, chat_requested, withdrawn, voided); confirmation flag stored per item at log time. From intent 004 | — (pending owner) |
