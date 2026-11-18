# 008 – Plan

**Status:** approved 2026-11-18 (developer)
**Spec:** `docs/designs/008-cgl-group-view.md`

1. **Tests first:** `crates/journey-core/tests/group.rs`.
2. **Core:** `crates/journey-core/src/group.rs` (`GroupMember`, `GroupArea`,
   `group_area`). Export it and `STAGES` from `lib.rs`.
3. **Store:** `crates/web/src/store.rs`, `joined_on_many`.
4. **Web:**
   - `crates/web/src/views.rs`: `GroupCard`, `Strip`, `strip()`;
     `STAGE_NAMES` made public.
   - `crates/web/src/lib.rs`: `members()` loads events and join dates
     together. `group_cards()` builds the cards. Giving is skipped unless
     `giving_visible_to_cgl`.
   - `crates/web/templates/members.html`: the "Your CG by area" section.
   - `crates/web/templates/base.html`: strip and row styles.
5. **Checks:**
   - `cargo test -p journey-core`.
   - Clippy and fmt on the changed files. The protected `worked_examples.rs`
     has a pre-existing clippy and fmt finding that is left alone.
   - `tests/smoke.sh`, plus a member gets 404 on `/members`.
