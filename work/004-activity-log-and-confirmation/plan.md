# 004 – Plan

**Status:** approved 2026-10-28 (developer) · **Spec:** [`docs/designs/004-activity-log.md`](../../docs/designs/004-activity-log.md)
**Date:** 2026-10-28

The spec's *Detailed Implementation Plan* is the source for file contents. This
plan fixes the order, the slices, and what "done" means for each. Item numbers
(#n) refer to that section of the spec. If implementation departs from this
plan, update this file in the same commit.

## Slice 1 – Doc updates (proposals, pending owner sign-off)

| File | Change | Spec |
|---|---|---|
| `docs/domain/brighton-journey.md` | Giving has no stages, isn't pro-rated, and isn't verified. Add the five rule kinds. Pro-rating and stage drop apply to Prayer only. Close Q5. Add a change log entry. | #19 |
| `docs/product-brief.md` | Pro-rated tracking applies to Prayer only. Giving is logged as months given. Capability 4: no comparison between members, "areas to grow", member list with "last updated". Add the guiding principle. | #20 |
| `work/004-activity-log-and-confirmation/intent.md` | Giving moves into scope. Add goal 9 (CG time). | #21 |
| `work/006-pro-rated-tracking/intent.md` | Narrowed to Prayer only. | #22 |
| `work/README.md` | Update the 006 row. | #23 |
| `CLAUDE.md` | Fill in the Stack section. | #25 |
| `.claude/skills/scoring-domain/SKILL.md`, `.claude/skills/privacy-rbac/SKILL.md` | Giving rules and visibility. No views above the CGL. | #26 |

**Done when:** no anchor doc still says Giving is pro-rated or verifiable, and
every change is marked "proposed, pending owner sign-off".

## Slice 2 – `journey-core` (pure Rust, test-first)

Order:

1. `Cargo.toml` (workspace, #1) and `crates/journey-core/Cargo.toml` (#2).
2. `catalogue/catalogue.toml` (#9): the seed for all 10 areas, transcribed from
   domain §2.
3. `crates/journey-core/tests/worked_examples.rs` (#8). **Written first; the
   tests are expected to fail.**
4. `catalogue.rs` (#3), `events.rs` (#4), `journey.rs` (#5), `access.rs` (#6)
   and `lib.rs` (#7), until all the tests pass.
5. Add the test file to `.claude/protected-paths`.

**Done when:**
- `cargo test -p journey-core` passes all worked examples;
- `cargo clippy -p journey-core --all-targets -- -D warnings` and
  `cargo fmt --check` are clean;
- every branch of `next_state`, `can` and the five rule kinds is exercised by a
  test;
- the `verifier` subagent confirms it against the spec.

## Slice 3 – Cloudflare spike (throwaway, outside the repo)

A `workers-rs` Worker that reads and writes one D1 table and renders one
`askama` template, run under `wrangler dev --local`.

**Done when:** it works, or the blocker is written down and the spec's stack
is revisited.

## Slice 4 – Worker, D1, pages

Items #10–#18, in this order:
1. migration and dev seed;
2. `store.rs`, then `actor.rs`;
3. templates and routes;
4. `wrangler.toml`;
5. `tests/smoke.sh`;
6. deploy to the `dev` environment only.

Before the first deploy, change the account's `workers.dev` subdomain or use a
custom domain, so the address doesn't show the developer's name.

**Done when:** `tests/smoke.sh` passes CUJs 1–7, and CUJ 8 has been checked by
hand on phones.

## Not in this plan

Login (intent 001), the Canva import, dashboards, Prayer's stage, and the
daily practice loop.
