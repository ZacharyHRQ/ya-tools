# 006 – Plan

**Status:** approved 2026-11-18 (developer)
**Spec:** `docs/designs/006-per-cycle-and-pro-rating.md`

## Files and order of work

1. **Tests first:** `crates/journey-core/tests/pro_rating.rs` with the cases in
   spec §5. They fail to compile until step 2.
2. **Catalogue type:** `crates/journey-core/src/catalogue.rs`. Add
   `ActivityType.per_cycle` (serde default false) and `Area::is_pro_rated`.
3. **Counting:** `crates/journey-core/src/journey.rs`.
   - `pro_rated()`.
   - `Counting::new` takes the catalogue and the join date, and filters
     per-cycle vs carry-over items.
   - `Rule::Count` on a per-cycle type uses the scaled `n`.
   - `area_view_for`; `area_view` delegates to it with `joined = cycle.start`.
   - `{n}` / `{s}` substitution in `next_step`.
   - Export from `lib.rs`.
4. **Seed data:** `catalogue/catalogue.toml`. `per_cycle = true` on `pnp`,
   `gave`, `lesson`. Equipping stage 2 `next_step = "Attend {n} Equipping
   lesson{s}"`.
5. **Web:**
   - `crates/web/src/store.rs`: `joined_on`.
   - `crates/web/src/lib.rs`: the journey page loads the join date and passes
     it to `area_view_for`. The Giving ticks start at the join month. The
     scaled-target note goes on pro-rated cards.
   - `crates/web/src/views.rs`: "You've walked every stage in this area" (drop
     "this cycle", now wrong for carry-over areas).
6. **Prayer stages (waits on owner):** after `worked_examples.rs` is removed
   from `.claude/protected-paths`:
   - In the catalogue, Prayer becomes `display = { kind = "stages" }` with
     stages `count pnp` 1 / 3 / 8 / 10 and next steps "Attend a PnP", "Attend
     {n} PnP" ….
   - The two `AreaView::Count { label: "PnP attended this cycle" … }`
     assertions in `worked_examples.rs` (voided entry, outside the cycle)
     become `stage == 1` / `stage == 0`.

## Checks

`cargo fmt --check && cargo clippy --all-targets -- -D warnings`,
`cargo test -p journey-core`, `tests/smoke.sh` (needs `wrangler dev`).
