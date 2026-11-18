# 007 – Plan

**Status:** approved 2026-11-18 (developer) · **Spec:** `docs/designs/007-member-dashboard.md`

1. **Tests first:** the overall-stage and focus cases in
   `crates/journey-core/tests/group.rs`.
2. **Core:** `overall_stage`, `cg_focus`, `CgFocus` and `FOCUS_MIN_MEMBERS`
   in `crates/journey-core/src/group.rs`.
3. **Web:**
   - `Store::cg_mates`.
   - In `lib.rs`: `group_members`, `group_areas`, `member_views`,
     `focus_lines` and `member_focus`. The journey page and Members tab gain
     the overall stage and focus.
   - Templates: `journey.html` and `members.html`. Styles in `base.html`.
4. **Checks:** core tests, clippy, and smoke ("overall stage for member and
   CGL").
