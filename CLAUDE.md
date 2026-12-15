# Discipleship Journey Tracker

A discipleship tool for Young Adults (YA) that lays the foundation for them to
graduate to BA. Members track growth across 10 categories tied to the Brighton
Journey; Cell Group Leaders (CGLs) verify members' milestones and see group insights;
and the Zone Leader / Super Admin (Huiting) oversees the YA zone, verifies CGLs,
and manages accounts and CGs.

**This app is a tool for discipleship, not a competition or a measure of faith.**
Every feature, label, and chart must respect that (see `pastoral-tone` skill).

## Anchor docs (read first)

- `docs/product-brief.md` – purpose, roles, principles, scope. Standing truth.
- `docs/domain/brighton-journey.md` – categories, stages, verification,
  pro-rating, scoring. Business-logic source of truth.

Intents, specs, and code must not contradict these. If they need to, the anchor
doc changes first, with owner sign-off.

## How we work (AI-native SDLC)

Plan and Design use the **Elephant-Goldfish Model** (EGM plugin, `/egm:*`).
Project context for the Elephant: `.claude/skills/discipleship_elephant`.

Every change flows through a committed artifact chain:

1. **Intent** – `/egm-brainstorm` (or the `intent-template` skill) → `concepts_brief.md`
   → saved as `work/NNN-slug/intent.md`. Accepted by product owner.
2. **Spec** – `/egm-draft` → `docs/designs/NNN-slug.md`, registered in
   `docs/designs/SITEMAP.md`. Then `/egm-review` (goldfish swarm) and `/egm-resolve`.
   Go/no-go by a human.
3. **Plan** – plan mode → `work/NNN-slug/plan.md`: files, order of work, tests.
   Approved before coding. If implementation departs from the plan, update
   `plan.md` in the same commit.
4. **Code + tests** – verified by the `verifier` subagent; evidence pasted into the PR.
5. **PR** – reviewed against `REVIEW.md`. Claude never merges to `main`.
6. **Maintain** – `/egm-drift-report` weekly; each divergence becomes a fix
   (doc or code — a human decides) or a new intent.

Do not start a later stage until the previous artifact is accepted.
Index and gates: `work/README.md`.

## Stack

Chosen in design 004 (`docs/designs/004-activity-log.md`), ahead of intent 001:
Rust on Cloudflare Workers (`workers-rs`), D1 (SQLite), `askama` server-rendered
HTML. Pure business rules live in `crates/journey-core` (no Worker deps).

- Install: `curl -fsSL https://ix.dev/blaze | sh -s -- --version 0.20261202.1` (for `blaze`), plus `rustup target add wasm32-unknown-unknown && cargo install worker-build` (for Cloudflare Worker Wasm bundling)
- Dev server: `npm run dev` (or `npx wrangler dev --local --env dev`)
- Deploy locally (GitHub Actions runs CI only): `npm run deploy:dev` / `npm run deploy:uat`
- Env schema (Varlock): `.env.schema` + `.env.{dev,uat,production}` (keep secrets in `.env.local` or GitHub Secrets); check with `npm run env:load` and `npm run env:scan`
- Test: `blaze test -p journey-core && tests/smoke.sh`
- UI tests (Playwright, starts its own Worker on :8790 with a fresh seeded DB):
  `cd tests/ui && npm install && npx playwright install chromium && npx playwright test`
- Lint / format / typecheck: `npm run fmt:check && blaze check -p journey-core` (`crates/web` Wasm checks/builds run via `cd crates/web && worker-build --release`)

## UI skills

When writing or changing HTML, CSS or client-side JS (`crates/web/templates/`,
`crates/web/static/`), use these skills:

- `modern-web-guidance` (Google Chrome's plugin, enabled in `.claude/settings.json`):
  search it **before** building a UI pattern (dialog, tabs, card grid, forms,
  dark mode, motion, a11y, performance) and follow the retrieved guide. Its
  examples are vanilla HTML/CSS/JS, which fits our server-rendered `askama` pages.
  Its `chrome-extensions` skill doesn't apply here.
- `pastoral-tone`: every label, empty state and chart caption.
- `privacy-rbac`: anything that shows another person's data.

## Glossary

- **YA / BA** – Young Adults / Brighton Adult. The app guides people through YA into BA.
- **CG** – Cell Group. **CGL** – Cell Group Leader.
- **Member / Mobs** – end users; can view and edit only their own profile and progress.
- **Category** – one of the 9 discipleship areas, each grounded by a bible verse.
- **Stage** – progression level within a category (the ministry sources call it "tier"; renamed 2026-10-27, pending owner sign-off).
- **Verifiable milestone** – item (e.g. gospel read, verse memorised) that counts only after CGL approval.
- **Pro-rated** – prayer targets scaled from the member's join date to cycle end. (Giving has no targets: it's logged as months given.)
- **Cycle** – tracking period; current cycle ends before Jan 2027.

## Architectural rules

- Store an **append-only activity + verification log**. Derive points, stages, %,
  charts, and insights from it. Never store a mutable "current score" as truth.
- Authorization is enforced server-side on every query, not just hidden in the UI.
- Categories, stages, verses, and cycle dates are **data**, not hard-coded.
- Every write records `entered_by` (member or CGL acting on their behalf).

## Recurring mistakes

<!-- Add a line here whenever Claude makes the same mistake twice. -->
