# 013 – Plan

**Status:** approved 2026-11-18 (developer) · **Spec:** `docs/designs/013-cg-trend.md`

1. **Tests first:** `crates/journey-core/tests/trend.rs`.
2. **Core:** `crates/journey-core/src/trend.rs` (`TrendMonth`, `cg_trend`,
   `moved_up`). Export them.
3. **Web:**
   - `views.rs`: `TrendView`, `TrendChart`, `trend_chart`.
   - `lib.rs`: `App::trend` builds the monthly cut-offs and the summary. The
     Members page gains a `trend` field.
   - `members.html` gets the chart section, with styles in `base.html`.
4. **Checks:** core tests, clippy, smoke ("CG trend shown to the CGL").
