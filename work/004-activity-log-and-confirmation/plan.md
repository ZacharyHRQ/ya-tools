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

## Departures from the spec (recorded 2026-10-28, slice 2)

*   **`journey-core` API**: `Display::YesNo` for Membership (Q3);
    `AreaView::Later` dropped; `AreaView::Stages` has `progress` and
    `being_defined`; `Area.order` dropped (array order is used); `verse` is
    optional; stages are `Vec<Stage { next_step, rule: Option<Rule> }>` (4
    required); `Rule::Has.value` is optional; `ActivityType.progress_label`
    added; `Scope { leads }`; `can()` takes the catalogue (for the Giving flag);
    `confirm_all_candidates()` added.
*   **`can()` needs `Role::Cgl` *and* a current lead** for CGL powers.
*   **"Let's chat" can be noted again** (`LetsChat + chat_requested → LetsChat`),
    so the CGL can update the note.
*   **Only `source = member` entries wait for confirmation.** Slice 4 must
    record every entry a CGL makes, including their own, as `source = cgl`.
*   **Evangelism stage 3** counts only "invited 3 friends". The "or 1 invitee
    signed up as CG member" half is deferred with stage 4 (records about other
    people, open decision 8).
*   **Catalogue validation** also rejects: cycle end before start, empty
    `all_of`/`one_of`, unknown `has` values for pick-lists, retired types in
    rules.
*   **`rustfmt.toml`** sets `max_width = 120`.

## Departures in slices 3–4 (recorded 2026-10-29)

*   **No separate spike.** The `workers-rs` + D1 + `askama` check was done
    by building the real `crates/web` crate; it compiled and passed the smoke
    test locally, so a throwaway spike added nothing.
*   **`rust-toolchain.toml` pins Rust 1.91** (worker 0.8 needs it).
*   **Routing is a single `match` on method and path** instead of the
    framework `Router`, so handlers are plain methods.
*   **The database enforces append-only**: triggers on `events` refuse
    `UPDATE` and `DELETE`.
*   **`CHURCH_UTC_OFFSET_HOURS = 8`** is an assumption (Singapore time) for
    "today" and displayed dates. Confirm or change it in `wrangler.toml`.
*   **CGLs can't log Giving for a member** while `giving_visible_to_cgl` is
    off. The Giving pick and form return 404 for them.
*   **Speed and feedback (2026-10-29, after first use):** every response has
    `Server-Timing: app;dur=N`. Independent D1 reads run concurrently, and
    people already loaded aren't fetched again: server time went from
    ~200–450 ms to 40–120 ms. Pages now give instant feedback: a press
    state, a top progress bar, "Saving…" on submit buttons, and Speculation
    Rules prefetch on touch (excluding `/dev/*`). This is a small inline
    script; every page still works without it.
*   **The dev seed** is `seeds/dev.sql` (applied with `wrangler d1 execute`),
    not a migration, so it can never reach production.

## Revision 1 – feedback round (2026-10-30)

From `work/feedback/2026-10-30-dev-preview.md`. The reviewers used the
clickable prototype and preferred its structure.

*   **Tabs are back** (this reverses spec goals 2–3, "one home screen"):
    *   members: My journey · Log · My log
    *   CGLs: To confirm · Members · My journey · My log
*   **Welcome guide** at `/guide`, adapted from Bryan's prototype with the
    disclaimer. It opens on first visit (`seen_guide` cookie) and is always
    linked in the footer. It doesn't use the term "BA" until its meaning is
    settled.
*   **Overview grid** at the top of every journey: one row per area, four
    stage cells, or a short value (months given, PnP count, baptised).
*   **Grounding verses** from Bryan's prototype on every area card, marked as
    proposed (domain Q9).
*   **Log page**: one collapsible drop-down per area, stacked.
*   **Delete**: one action on My log and on a member's own area pages. It's a
    withdraw event while the item waits and a void once it counts. Deleted
    entries leave My log; area history keeps them crossed out.
*   **Reflection**: an optional note when a member logs for themselves,
    stored as the note on the `submitted` event (`Item.reflection`). Only that
    member sees it; it's never shown to the CGL.
*   **Smoke test**: 13 checks (adds guide, tabs, private reflections, delete).

Waiting on others: `work/feedback/2026-10-30-discussion-points.md`.

## Revision 2 – logging on your own time (2026-11-15)

Goal: members log in their own time, not only during the CG minutes.

*   **Weekly check-in** at `/checkin`: one screen of the activities flagged
    `weekly = true` in the catalogue. Tick what you did; a detail field
    appears only when needed. Everything is logged with today's date. Giving
    already logged this month shows as done. Each entry gets its own request
    key derived from the form's key, so a double tap logs once.
*   **Quick log**: up to three one-tap buttons on the member's own journey,
    the field-free (or month-only) weekly activities they log most. Uses
    `short_label` from the catalogue. `POST /log` now defaults a missing
    person to "me" and a missing date to today.
*   **Installable app**: `/manifest.webmanifest` with icons (regular,
    maskable, apple-touch) and Android shortcuts (Weekly check-in, Log,
    My log). There's no service worker, so the app needs a connection. The
    Guide explains how to add it to the home screen.
*   **Validation shared**: `App::submission()` builds and checks every new
    entry for Log, quick log and the check-in.
*   **Not done yet**: weekly reminders (need real login, intent 001; on
    iPhone they also need the app on the home screen); QR codes at events.
*   **Smoke test**: 16 checks.

## Open from slice 2

*   **Lifetime milestones vs the cycle.** Every area counts only activities
    dated inside the cycle. Someone baptised in 2019 would show "Not yet
    baptised", and Begin modules and gospels read before 2026 wouldn't count.
    Domain §6 (carry-over) is TBD. Needs a decision before slice 4.
*   **The protected test file** (`tests/worked_examples.rs`) fails `cargo fmt
    --check` (26 hunks) and one clippy lint (`single_element_loop`, line 244).
    These are formatting-only fixes, so a human must unprotect it, run
    `cargo fmt`, fix the loop, then protect it again.

## Not in this plan

Login (intent 001), the Canva import, dashboards, Prayer's stage, and the
daily practice loop.
