# 015 + 016 – Library tab and per-year areas

**Status:** accepted 2026-11-30 by the developer as product owner (no Goldfish review) · **Date:** 2026-11-30 · **Author:** developer (Claude drafting)
**Intents:** `work/015-milestone-library/intent.md`, `work/016-per-year-areas/intent.md`
**Domain:** `docs/domain/brighton-journey.md` §2, §2a, §5, §6 (updated 2026-11-30)

One design for both intents: they change the same catalogue and the same
`journey-core` functions, and ship together.

## 1. Decisions

| # | Decision |
|---|---|
| 1 | Stage names, card lines, per-stage "what to expect" text, Library verses and the books list are **catalogue data**. `STAGE_NAMES` in `views.rs` and the stage list hard-coded in `guide.html` go. |
| 2 | Two new rule kinds: `always` (Membership Stage 1, "no requirement") and `average` (Giving: the mean of the year's band scores). |
| 3 | A pick field may carry `scores`, one number per option (Giving: 2.5 / 7 / 10). `average` may only name a type with scores. |
| 4 | An area may say `window = "year"` (Giving, Prayer, Equipping). Its stages count only entries whose `occurred_on` falls in the calendar year asked for. Other areas count all-time. "This year" is the year of `App.today`, which is already in the church's time zone. |
| 5 | Every view is computed on a **basis**: `Year(y)` (this year as it is) or `Carried(y)` (per-year areas take the higher stage of `y` and `y − 1`). |
| 6 | `Carried` feeds the summaries: Overall stage and its "n of m at Stage k" line, CG shared focus, CG trend. `Year` feeds everything about one area: journey cards, area pages, radar, strengths / areas to grow, the CGL's by-area cards. So 1 January never lowers a summary, and area cards still show a fresh year honestly. |
| 7 | An area may say `in_overall = false` (Membership). It stays out of Overall stage, strengths / areas to grow, CG focus and trend, as it did while yes/no. The radar and CGL by-area cards show it by stage. |
| 8 | The Library tab **replaces the Quiz tab** for members and CGLs. Routes: `/library` (stage cards), `/library/stages/{1-4}`, `/library/verses`, `/library/books`; `/quiz` stays and sits under the same tab. |
| 9 | `book` becomes a pick from the Library list. The rule stays `distinct` over every logged book, so free-text books logged before today keep counting (domain §2a). |
| 10 | Area pages of per-year areas list the member's stage for each year they logged something ("2026, this year: Stage 2 · Growing in Devotion"). Whoever may open the area page sees it: the member, and their CGL except for Giving (member-only). |
| 11 | No schema change, no migration. Everything is derived from the existing log. |

## 2. Catalogue

```toml
[[stages]]                       # exactly 4, in order
name = "Starting Out"
line = "Build foundations of faith and take your first steps in following Jesus within the church community!"

[[areas]]
id = "prayer"
window = "year"                  # optional; only "year" is allowed
# in_overall = false             # optional; default true

[[areas.stages]]
next_step = "Attend 1 PnP this year"
expect = "Attend at least one Prayer n Praise (PnP) gathering during the year."   # Library text
rule = { count = { type = "pnp", n = 1 } }

# Membership stage 1:  rule = "always"
# Giving stage 2 / 3:  rule = { average = { type = "gave", at_least = 5.0 } } / at_least = 7.0

[[activity_types]]
id = "gave"
field = { kind = "pick", options = ["<5% of income", "5–7% of income", "7–9% of income", "≥10% of income"], scores = [2.5, 6.0, 8.0, 10.0] }

[library]
books_note = "After reading all four Gospels, choose at least two of these books for Stage 3, or at least three for Stage 4."

[[library_verses]]
label = "Graduation"
reference = "Psalm 23:6"
text = "Surely your goodness and love will follow me all the days of my life, and I will dwell in the house of the Lord forever."
```

The Books page lists the `gospel` and `book` pick options, so the list exists
once. Validation adds: exactly 4 `[[stages]]`; `scores` length equals
`options`; `average` names a type with scores; `window` is `"year"`.
`always` and `average` are allowed anywhere a rule is.

Rules follow domain §2 exactly. Changes from today: Membership becomes staged
(`always`, then `has baptised` ×3); Giving S1 `has gave`, S2–S3
`average ≥ 5`, S4 `average ≥ 10`; Good Works S3 `one_of [count gw_event 3,
count bc_project 1]`; Evangelism S3 `all_of [count invite 3, count
invitee_joined 1]`. Quiz Psalm 119:105 text follows the Library wording.

## 3. `journey-core`

```rust
pub enum Basis { Year(i32), Carried(i32) }

pub fn area_view(cat, area_id, items, basis: Basis) -> Option<AreaView>;
pub fn group_area(cat, area_id, members, items, basis: Basis) -> Option<GroupArea>;
pub fn overall_stage(cat, views) -> Option<u8>;          // skips in_overall = false
pub fn member_insights(cat, views, include_member_only);  // strengths / to-grow skip in_overall = false
pub fn cg_trend(...)                                      // uses Carried(cutoff year)
pub fn active_years(cat, area_id, items) -> Vec<i32>;     // years with counted entries, newest first
```

- `Carried(y)` on a per-year area evaluates `Year(y)` and `Year(y − 1)` and
  returns the view with the higher stage (ties: `y`).
- The progress text of a per-year area starts "This year:" (or "In 2025:").
- `average` with no entries in the year is not met. Scores are matched to
  values with the same normalising as `has`. A value with no score (old data)
  is left out of the mean.
- `cg_focus` gets `Carried` group areas from the caller, and `cg_trend` uses
  `Carried` internally. Neither signature changes.

## 4. Web

- **Tabs:** `("Library", "/library", icons::LIBRARY)` replaces Quiz in both
  role tab lists. `/library/*` and `/quiz` mark it active.
- **`/library`:** a sub-nav (Stages · Memory verses · Books · Quiz, as links
  with `aria-current`), then four stage cards in a 2×2 grid on phones. Each
  card is a link showing "Stage n", the name and the line.
- **`/library/stages/{n}`:** the stage's name and line, then every area in
  catalogue order: **area name** and its `expect` text. Back to `/library`.
- **`/library/verses`:** each Library verse as label, reference and text.
- **`/library/books`:** Gospels, `books_note`, then the Library list.
- **Guide:** "The four stages" comes from `catalogue.stages`.
- **Area page** (per-year areas only): a "By year" block above the entries,
  one line per active year, newest first; the current year is marked
  "this year". Note under it: "Counts from 1 January each year: a fresh start
  every year."
- **Journey and Members:** the callers pick the basis per decision 6.

Copy follows `pastoral-tone`: a new year is "a fresh start", never "dropped".
The Library shows no personal progress.

## 5. Tests

- `worked_examples.rs` (protected; the spec changed, so the owner unprotects
  it): Membership is staged (`stage 1` with nothing logged, `stage 4` once
  baptised); Giving averages (three `<5%` stays Stage 1; `<5%` + `≥10%` →
  average 6.25 → Stage 3; all `≥10%` → Stage 4).
- New `per_year.rs`: entries from last year don't count this year; `Carried`
  keeps last year's stage in January; logging early in the year never lowers
  Overall; past-year views; `active_years`.
- Catalogue: `always`, `average`, `scores` length, `average` on a type without
  scores is rejected, `window` value, exactly 4 stages, Library data parses.
- Existing `all_time`, `coverage`, `group`, `insights`, `trend` updated for
  the new signatures and rules (Good Works S3, Evangelism S3, Membership).
- `tests/smoke.sh`: `/library`, `/library/stages/2`, `/library/verses`,
  `/library/books` return 200.

## 6. Rollout

Dev only (`wrangler deploy --env dev`). No migration. Members on dev will see
their Giving, Prayer and Equipping count from 1 January 2026, and Membership
at Stage 1 at least.
