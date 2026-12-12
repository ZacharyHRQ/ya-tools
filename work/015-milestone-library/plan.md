# Plan – 015 + 016 (Library tab, per-year areas)

Design: `docs/designs/015-library-and-per-year.md`. One branch:
`feature/015-016-library-per-year`. Intent 016 has no separate plan: it
points here.

## Order of work

1. **Tests first** (`journey-core/tests`): update `worked_examples.rs`
   (owner unprotects it), add `per_year.rs` and catalogue tests. They fail.
2. **Catalogue types** (`catalogue.rs`): `StageInfo`, `Library`,
   `LibraryVerse`, `Rule::Always`, `Rule::Average`, `Field::Pick.scores`,
   `Area.window`, `Area.in_overall`, `Stage.expect`; validation. Drop `Eq`
   where `f64` enters.
3. **Seed data** (`catalogue/catalogue.toml`): stages, rules, `expect` text,
   Library verses, books, Psalm 119:105 quiz text.
4. **Views** (`journey.rs`): `Basis`, year filtering, `average`, `always`,
   progress prefix, `active_years`.
5. **Summaries** (`group.rs`, `insights.rs`, `trend.rs`): basis parameter,
   `in_overall`.
6. **Web** (`lib.rs`, `views.rs`, templates): Library routes and templates,
   tab swap, `LIBRARY` icon, guide stages from data, `STAGE_NAMES` →
   catalogue, area page "By year", basis per caller. Search
   `modern-web-guidance` before the card grid and sub-nav.
7. **Smoke** (`tests/smoke.sh`): Library routes.
8. `cargo fmt --check && cargo clippy --all-targets -- -D warnings`,
   `cargo test -p journey-core`, `tests/smoke.sh` against
   `wrangler dev --local --env dev`; `verifier` subagent.
9. Deploy to dev (`npx wrangler deploy --env dev`); PR to `main`.

## Files

`catalogue/catalogue.toml` · `crates/journey-core/src/{catalogue,journey,group,insights,trend,lib}.rs` ·
`crates/journey-core/tests/{worked_examples,per_year,all_time,coverage,group,insights,trend}.rs` ·
`crates/web/src/{lib,views}.rs` · `crates/web/templates/{base,guide,area,library,library_stage,library_verses,library_books}.html` ·
`crates/web/templates/icons/library.svg` · `tests/smoke.sh` ·
`docs/designs/SITEMAP.md` · `work/README.md`
