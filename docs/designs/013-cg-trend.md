# 013 – CG trend over time

**Status:** accepted 2026-11-18 by the developer as product owner (no Goldfish review). **The pastor still needs to answer Q7** (does a group trend risk turning into pressure?).
**Intent:** `work/013-cg-trend/intent.md`

## 1. Decisions on the intent's open questions

| # | Question | Decision |
|---|---|---|
| 1 | Measure | **Both:** bars for entries logged per month, and a line for the CG's growth. |
| 2 | Shape | **One small chart per CG** (bars and line), plus "Moved up since {last month}: {areas}" for the per-area view. No per-area lines, so the chart stays readable on a phone. |
| 3 | Window | **This cycle**, from its first month to now. |
| 4 | When an entry counts | **From when it was logged or confirmed** (`recorded_at`), never from the date it happened. A September PnP logged in November shows up in November, and a gospel confirmed in October counts from October. |
| 5 | Small CGs | Hidden below **4 members**, the same threshold as the shared focus (design 007). |
| 6 | Summary sentence | **Yes.** It compares this month with last month, and says "Quiet months are normal" when it's lower. It never says "behind". |
| 7 | Pastor | **Open.** Built CGL-only so it can be judged on the preview. |

## 2. Measures

- **Entries logged:** `submitted` events across the CG recorded in that month.
- **Growth at a month's end:** replay the log as it stood at the cut-off. For
  each staged area, take the CG's average stage ÷ that area's defined stages.
  Growth is the average of those shares, from 0 to 1.
  - Members count only from their join date (design 006).
  - Areas without stages are left out.
  - Pending items don't count, as everywhere else.
- **Cut-off:** the month's last second in church time (UTC+8), or now for the
  current month.

## 3. Screen

On the CGL's Members tab, in "Your CG by area", after the shared focus: "How
the CG has moved this cycle". It's an SVG with grey bars per month, a green
growth line, three-letter month labels, a legend ending "(no one is shown on
their own)", then the summary lines. Members never see it, because the page
returns 404 for them.

## 4. Interfaces

`journey-core::cg_trend(catalogue, members, events, cycle, months) ->
Vec<TrendMonth>` and `moved_up(before, after)`. Both are pure. `web::views::trend_chart` lays out the chart.

## 5. Tests

`tests/trend.rs`:
- Entries are counted by when they were logged.
- Growth rises as the CG moves up, and `moved_up` reports it.
- Members count from when they joined.
- An entry counts from when it was confirmed.

Smoke: the CGL sees the trend.
