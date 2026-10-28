# 004 – Activity Log, Giving & CGL Confirmation

*   **Author:** developer (via EGM draft)
*   **Status:** Accepted by the developer as product owner, 2026-10-28 (Goldfish review skipped; can be run later)
*   **Date:** 2026-10-28
*   **Intent:** [`work/004-activity-log-and-confirmation/intent.md`](../../work/004-activity-log-and-confirmation/intent.md)
*   **Brainstorm:** `concepts_brief.md` (decisions 1–24, Goldfish review 2026-10-27)

--------------------------------------------------------------------------------

## Overview

Members of a Cell Group (CG) record what they do on their discipleship journey:
a gospel read, a verse memorised, a PnP attended, a month they gave. These go
into one append-only log, and everything they see comes from it: their stage in
each area, their history, and what is waiting for their Cell Group Leader (CGL).
A few milestones need the CGL to confirm them, ideally in person at the monthly
CG meeting. Everything else counts on the member's word.

The app replaces a Canva workbook that members edit by hand. The design aims to
be **smaller and easier to use than the workbook**. A member has one home screen
and one button to log something. A CGL has one screen that shows what to confirm
and who has updated.

**Guiding principle:** the app helps each person grow in faith and never compares
them with anyone else, because everyone's faith is individual. Every screen must
make sense if the CGL turned their phone round and showed it to the member
sitting next to them.

## The Problem

Today members keep their progress in a shared Canva workbook.

*   **It is hard to update.** Members have to find their row and edit cells by
    hand on a phone, so they put it off and the workbook goes stale.
*   **CGLs can't see who has updated.** This is the main thing CGLs tried to do
    with the workbook, and it was hard to see.
*   **Nothing can be confirmed.** Milestones the ministry wants a leader to
    hear, such as a verse recited, have no place to be confirmed.
*   **It shows everyone's progress to everyone.** A shared sheet invites
    comparison, which goes against the purpose of the journey.

The proposed solution is a small, mobile-first web app with one log per member,
a short confirmation queue for the CGL, and screens that show each person only
their own journey.

## Goals

1.  **Logging takes three taps.** From the home screen: tap **Log** → pick what
    you did (grouped by area) → tap **Save**. Today's date is filled in, and the
    detail field (which gospel, which verse) appears only when it's needed.
    Target: under 15 seconds on a phone.
2.  **One home screen per member.** It lists every area as a card showing where
    the member is and their next step. Tapping a card opens that area's entries.
    There's no separate history tab.
3.  **One home screen per CGL.** The top part is "To confirm", grouped by member.
    Below it is the member list sorted by name, with a "last updated" date for
    each person. Tapping a member opens their journey and lets the CGL log on
    their behalf.
4.  **Stages are worked out from the log and never stored.** They use a small
    fixed set of rule kinds (count, distinct count, all-of, one-of, yes/no)
    defined as data, so the open domain questions (Q1–Q9) stay data edits.
5.  **Giving is logged as "I gave this month".** No amounts, no percentages, no
    stage. The Giving card shows the months given in the current cycle as
    ticks. Giving is never confirmed by a CGL and never compared.
6.  **Confirmation is light and relational.** Only milestones flagged "needs
    confirming" wait; known cases are gospels read and memory verses. The CGL
    taps **Confirm** or **Let's chat**, and there's no reject. A pending item
    shows in the member's area card at once as "waiting to share with [CGL]".
7.  **Mistakes are easy to undo.** A member can withdraw a pending item or
    remove a mistaken entry. Behind the scenes a removal is a "void" event, never
    a deletion or an edit.
8.  **Everyday wording.** Plain labels everywhere ("Log", "To confirm", "Next
    step"). Ministry terms (PnP, Begin, BC, Beyond) carry a one-line
    explanation the first time they appear. Areas still being defined show a
    small "being finalised" tag instead of odd stages.

9.  **CG time is the main trigger.** The app is built to be used together in
    the Works segment of the CG meeting: members log since the last meeting,
    and the CGL confirms in person. There are no streaks, daily reminders or
    push notifications to drive use.

## Non-Goals

*   **Login and accounts** (intent 001). This design assumes each request comes
    with a known person and role. How people sign in is decided there.
*   **Any amount, percentage or regularity score for Giving**, and any Giving
    stage.
*   **Prayer's stage.** PnP attendance is logged and shown as a count. Its stage
    waits for pro-rated tracking (intent 006).
*   **Importing the Canva history** or backdating to Jan 2026 in bulk.
    `source = import` is reserved for later.
*   **Dashboards, charts, points, radar, strengths / areas to grow**, and stage
    counts per category (intents 007–009).
*   **Any view above the CGL** (zone or church), and anything that compares
    members, such as averages, rankings or sorting by progress.
*   **Notifications** by email or push, and replies on "Let's chat" notes.
*   **Admin screens.** Categories, milestones and rules are seed data that the
    developer edits.
*   **Equipping "finish a whole module"** and **Evangelism "invitee stayed"**
    criteria (deferred).

## Open Questions

*   **Anchor-doc changes need owner sign-off.** These are: Giving without
    percentages or stages, "stage" replacing "tier", and the no-reject states
    in domain §3. Until the owner signs off, they are proposals.
*   **How a "Let's chat" item ends**: CGL soft-close, expiry, or never. Also
    whether notes stay visible after the item closes.
*   **Dates and cycles**: the activity date decides the cycle (proposed),
    confirmation allowed after the cycle ends, earliest allowed date.
*   **Stage 0 and order**: "your first step is ahead" wording, and the rule
    "highest stage with all lower stages met".
*   **Who reads a CGL's own journey**, and whether the CGL's own entries need
    anyone to confirm them (currently: no one).
*   **CG changes**: a member moving CG with items pending, co-leaders, and a CG
    with no CGL. Depends on intent 001.
*   **Rollout target**: the rest of the 2026 cycle or the 2027 cycle, and
    whether the Canva workbook stays the record until the import exists.
*   **Giving visibility**: can the CGL see a member's Giving months, or only the
    member? Giving is the most private area.

## Critical User Journeys (CUJs)

### CUJ 1: Member logs an activity that counts at once

*   **Given**: Daniel is a member of CG Hope and is on his home screen.
*   **When**: He taps **Log** → **Attended PnP** → **Save**.
*   **Then**: A `submitted` event is stored with `occurred_on` = today,
    `entered_by` = Daniel, `source = member`, `requires_confirmation = false`.
    He returns home, the Prayer card shows the new count, and his "last updated"
    date in Grace's member list is today.

### CUJ 2: Member logs a verse that needs confirming

*   **Given**: "Memorised a verse" is flagged `needs_confirming` in the catalogue.
*   **When**: Daniel taps **Log** → **Memorised a verse**, types `Romans 12:1`
    and saves.
*   **Then**: The event stores `requires_confirmation = true`. The Word card
    shows "1 waiting to share with Grace" and the verse does not yet count
    toward his stage. The item appears under Daniel in Grace's **To confirm**.

### CUJ 3: CGL confirms or asks to chat

*   **Given**: Grace, Daniel's CGL, has three items from Daniel in **To confirm**.
*   **When**: At CG she taps **Confirm all for Daniel**, except one verse where
    she taps **Let's chat** and keeps the default note.
*   **Then**: `confirmed` events (by Grace) are stored for the confirmed items,
    and Daniel's stage is recalculated from the log. The other item gets a
    `chat_requested` event with the note. It stays pending, and Daniel sees the
    note on it. Confirm-all never includes items in "Let's chat".

### CUJ 4: Member logs giving

*   **Given**: It is October, and Joanna has not logged giving this month.
*   **When**: She taps **Log** → **I gave this month** → **Save**.
*   **Then**: A `submitted` event with `activity_type = gave` and `value =
    2026-10` is stored. Nothing needs confirming. Her Giving card shows a tick
    for October. If she logs October again, the app tells her it's already
    logged and doesn't add it twice.

### CUJ 5: Fixing a mistake

*   **Given**: Priya logged PnP twice for 2 Oct by mistake.
*   **When**: She opens the Prayer card, taps the duplicate and taps **Remove**.
*   **Then**: A `voided` event (by Priya, reason "logged by mistake") is stored.
    The entry stays in her history, crossed out, and no longer counts.

### CUJ 6: CGL logs on a member's behalf

*   **Given**: Marcus told Grace he finished Begin 1, but he hasn't logged it.
*   **When**: Grace opens Marcus from her member list → **Log for Marcus** →
    **Completed a Begin module** → `Begin 1` → **Save**.
*   **Then**: The event stores the subject Marcus, `entered_by` Grace and
    `source = cgl`. It counts immediately, and Marcus sees "added by Grace" on it.

### CUJ 7: Access is refused

*   **Given**: Samuel (a member) and a CGL of a different CG.
*   **When**: Either one requests Daniel's area page, or tries to confirm,
    withdraw or void one of Daniel's items.
*   **Then**: The server answers 404 and writes nothing. The check runs on the
    server for every request, not only by hiding buttons.

### CUJ 8: Logging together at CG (the main trigger)

*   **Given**: It's the Works segment of the CG meeting. The CGL has opened
    their home screen, and members have their phones.
*   **When**: The CGL says "two minutes to log". Each member taps **Log** for
    what they did since the last meeting. Anyone with a verse to share recites
    it, and the CGL confirms it on the spot.
*   **Then**: Each member's "last updated" date is today, the CGL's **To confirm**
    list empties as items are confirmed, and nobody's screen shows anyone
    else's progress. The whole flow fits in a few minutes of the meeting.

## Technical Plan (Architecture)

### Shape of the app

One small Rust web server renders HTML pages, using one SQLite database file.
There's no separate front-end app: every screen is a server-rendered page with
plain forms, which keeps it light on phones and keeps all rules in one place.
A little JavaScript may improve the forms (for example, showing the detail
field only after a type is picked), but every action also works without it.

```text
 phone browser
     │  GET page / POST form
     ▼
┌──────────────────────── Rust web server ────────────────────────┐
│  who-is-asking (stub until 001) ──► permission check            │
│        │                                   │                     │
│        ▼                                   ▼                     │
│   page handlers ──read──► journey core (pure functions) ◄── catalogue
│        │                   replay events → item states         (seed file,
│        │                   stage rules → stage + next step      loaded at
│        │                   giving months, last updated          start)
│        └──write (one transaction)──► events table (append-only)  │
└──────────────────────────────────┬───────────────────────────────┘
                                   ▼
                     SQLite file  +  scheduled off-machine backup
```

### 1. Catalogue (seed data, not code)

One version-controlled file, loaded and validated when the server starts. The
server refuses to start if the file is invalid. It holds:

*   **Areas**: id, display name, order, grounding verse (TBD for now), and an
    optional "being finalised" note.
*   **Activity types**: a stable id (never reused or deleted, only retired), the
    area it belongs to, its label, an optional detail field (a pick-list such as
    the 4 gospels or Begin 1–4, free text such as a verse reference, or a month
    for giving), `needs_confirming` (true/false), and a short "what to log" hint.
*   **Stage rules per area**: up to 4 conditions, one per stage, each built from
    the fixed rule kinds:
    *   `count(type) >= n`
    *   `distinct(type) >= n` (distinct by the detail value)
    *   `all_of[...]`
    *   `one_of[...]`
    *   `has(type, value)` (yes/no)
    
    A stage left empty means "still being defined". Areas without stages are
    marked `display: count` (Prayer for now) or `display: months` (Giving).
*   **Cycle**: start and end dates.

Activity types point to areas, rather than events storing an area. So moving
"Begin" from Mentoring to Word, or going from 10 areas to 9, is a catalogue
edit, and history stays as it is.

### 2. Events table (the only source of truth)

Rows are only ever added. There's no update or delete in application code.

| Field | Meaning |
|---|---|
| `id` | unique id |
| `item_id` | the item this event belongs to; equals `id` for `submitted` |
| `kind` | `submitted`, `confirmed`, `chat_requested`, `withdrawn`, `voided` |
| `subject_id` | the member whose journey this is |
| `actor_id` | who did this action (the `entered_by` for `submitted`) |
| `source` | `member`, `cgl`, `import`, `admin` |
| `activity_type` | catalogue id (`submitted` only) |
| `value` | detail value, e.g. `John`, `Romans 12:1`, `2026-10` |
| `occurred_on` | the date the activity happened (local church date) |
| `recorded_at` | server time the event was written |
| `requires_confirmation` | copied from the catalogue when submitted, so later catalogue changes don't rewrite history |
| `note` | for `chat_requested` and `voided` only |
| `request_key` | sent by the form to stop double-taps from logging twice (unique) |

An item's state comes from replaying its events in order:

```text
submitted ──(needs confirming, entered by member)──► pending ──confirmed──► counts
    │                                                  │  ▲
    │                                    chat_requested│  │ confirmed
    │                                                  ▼  │
    │                                               let's chat
    │                                   pending / let's chat ──withdrawn──► withdrawn
    └──(no confirming needed, or entered by CGL)──► counts ──voided──► voided
```

Each write runs in one transaction that first replays the item and checks the
action is allowed from its current state. So if a confirm and a withdraw arrive
together, the first wins, and the second gets "this item has already changed".

### 3. Journey core (pure functions, fully unit-tested)

With no database or web code involved:

*   `item_states(events) → items` – replays events into items with their state.
*   `stage(area, counting_items, rules) → {stage, next_step, progress_text}` –
    takes the highest stage whose condition and all lower ones are met.
    `progress_text` (e.g. "2 of 4 gospels · 3 verses") shows what has counted
    so far.
*   `giving_months(items, cycle) → set of months` for the Giving card.
*   `last_updated(member) → latest recorded_at` across that member's
    submitted events.
*   Every function takes the cycle as an input, so cycles can be added later
    without changes.

Stages are worked out on every page load. With one member's events (tens to a
few hundred rows), this is quick, and nothing is cached in v1.

### 4. Who is asking, and what they may do

*   Login is out of scope. A small stub turns each request into
    `Actor {person_id, role}`, for example from a development-only person
    picker like the prototype's. Intent 001 replaces the stub. Nothing else
    changes, because handlers only ever receive an `Actor`.
*   CG membership and the CGL assignment come from a minimal `cg_memberships`
    table with from/to dates. It's read at request time and never copied onto
    items, so a CGL change moves the queue automatically.
*   One permission function, `can(actor, action, item_or_member)`, holds the
    whole matrix:

| Action | Member (own) | CGL (members of their CG now) | Anyone else |
|---|---|---|---|
| View journey / history | yes | yes | no (404) |
| Log | yes | yes, on behalf (counts immediately) | no |
| Withdraw | own pending items they entered | no | no |
| Void | own entries | yes | no |
| Confirm / Let's chat | no | yes | no |
| See Giving | yes | **open question** | no |

### 5. Pages (server-rendered)

| Page | Who | What it shows |
|---|---|---|
| `GET /` | member | area cards: stage dots, next step, "waiting to share", Giving months, Prayer count, and the **Log** button |
| `GET /` | CGL | **To confirm** (grouped by member), the member list by name with "last updated", and a link to their own journey |
| `GET /log` | both | pick the activity, grouped by area → detail field if needed → date (defaults to today) → Save |
| `GET /areas/{area}` | owner or CGL | that area's entries with state, "added by", and Withdraw / Remove |
| `GET /members/{id}` | CGL | the member's home cards plus **Log for [name]** |
| `POST /log`, `/items/{id}/confirm`, `/chat`, `/withdraw`, `/void`, `/members/{id}/confirm-all` | as permitted | write one or more events, then redirect back with a short message |

Every response goes through the permission check. If a page or item is not the
caller's to see, the server returns 404, so it doesn't reveal that it exists.

### 6. Operations

*   **Backups**: the SQLite file is copied off the machine on a schedule, and a
    restore is tested before launch. With no stored scores, the log is
    everything.
*   **Logs**: each write logs the actor, event kind and request id. Logs never
    include note text or Giving values.
*   **Hosting**: any small host that runs one Rust binary with a persistent disk.
    The choice is recorded with intent 001's stack decision.

## Alternatives Considered

### Alternative A: Members tick the stage criteria they've met

*   **Pros**: Smallest possible build. It's close to how the Canva workbook
    works, and needs no rule kinds.
*   **Cons**: There's no history of what was actually done. It can't show
    Prayer counts or Giving months, or support later charts and pro-rating.
    When criteria change (Q1–Q9), every tick has to be re-checked by hand.
    Confirming "reached Word stage 2" is a bigger, vaguer judgement than
    confirming one verse.
*   **Reason for Rejection**: It saves a few days now and costs a rewrite later.
    Logging single activities was decided in the brainstorm.

### Alternative B: Store each member's current stage and update it on every write

*   **Pros**: Pages read one number instead of replaying events.
*   **Cons**: Breaks the architecture rule ("never store a mutable current
    score"). The stored number drifts from the log whenever a rule, flag or bug
    fix changes. Voids and late confirmations need extra care.
*   **Reason for Rejection**: Replaying a member's few hundred events on each
    page load is cheap, so the stored number buys nothing.

### Alternative C: A status column on each item instead of separate events

*   **Pros**: Simpler queries. "Pending" is a single column filter.
*   **Cons**: Edits in place lose who confirmed what and when. It can't show
    "removed by Priya: logged twice" or an earlier "Let's chat" note, and a
    mistaken confirm can't be traced.
*   **Reason for Rejection**: The append-only event log is a project rule, and
    replaying events gives the same answer with full history.

### Alternative D: Events record the area they belong to

*   **Pros**: Simpler to read a single row.
*   **Cons**: If the 10 areas become 9 (Q1), or Begin moves from Mentoring to
    Word (Q8), past rows would be wrong and an append-only log can't be edited.
*   **Reason for Rejection**: Events point to an activity type, and the
    catalogue maps types to areas.

### Alternative E: A separate front-end app (JavaScript single-page app + JSON API)

*   **Pros**: Richer interactions and offline support later.
*   **Cons**: Two codebases for one developer, permission checks in two places,
    heavier pages on older phones, and more to deploy.
*   **Reason for Rejection**: The screens are lists and short forms.
    Server-rendered pages do this with one codebase.

### Alternative F: Approve / reject for CGL confirmation

*   **Pros**: Simple to understand, and it's what the original domain doc said.
*   **Cons**: The app would tell a member their spiritual activity was
    "rejected". That's a pastoral moment, and the app is the wrong place for it.
*   **Reason for Rejection**: Replaced by Confirm and "Let's chat" (decided in
    the brainstorm, pending owner sign-off).

### Alternative G: Giving measured by amount, percentage, or months turned into stages

*   **Pros**: Matches the original milestone sheet (25% / 50% / ≥10%).
*   **Cons**: It measures something personal, needs pro-rating and stage drops,
    and turns generosity into a score.
*   **Reason for Rejection**: Giving records only whether someone gave in a
    month, with no stage (decided 2026-10-28).

### Alternative H: Daily engagement mechanics (streaks, badges, daily push reminders)

*   **Pros**: Proven to raise daily opens in consumer apps.
*   **Cons**: Most activities are weekly or monthly, so a daily nudge has
    nothing real behind it. Streaks create guilt when broken, and badges invite
    comparison. Both go against the guiding principle.
*   **Reason for Rejection**: The trigger is the CG meeting (goal 9). A real
    daily practice (see Future Improvements) is the healthier route.

### Alternative I: Host on Cloudflare Workers with D1

*   **Pros**: Free tier, no server to run, and a Cloudflare account already exists.
*   **Cons**: Rust has to run as WebAssembly inside Workers, with a more limited
    ecosystem than a normal Rust server. The database becomes D1 instead of a
    local SQLite file. Local development and testing are more awkward.
*   **Reason for Rejection**: Not rejected, but deferred. The hosting choice
    belongs to intent 001's stack decision. The design keeps storage behind
    one module so either host works.

--------------------------------------------------------------------------------

### Additional Resources

*   `docs/product-brief.md`, `docs/domain/brighton-journey.md` (anchor docs).
*   `work/004-activity-log-and-confirmation/intent.md` and the brainstorm brief.
*   Clickable prototype: `docs/designs/mockups/004-activity-log/index.html`.
    **Out of date:** it still has a separate "My log" tab and separate CGL tabs.
    Goals 2–3 replace these with one home screen each, and the prototype will
    be updated after this design is reviewed.

### Future Improvements

*   **Daily practice loop (new intent):** a "verse I'm learning" card to
    practise each day, then recite to the CGL at CG to be confirmed, and/or a
    one-chapter-a-day gospel reading tracker. This makes daily use spiritual
    rather than about keeping a number up.
*   **Celebrating with a person:** when a member moves up a stage, the CGL sees
    a short "Daniel reached stage 2 in Word" so they can celebrate it in person.
*   **Canva history import** using `source = import`.
*   **Prayer stage** once pro-rated tracking (intent 006) is decided.

--------------------------------------------------------------------------------

## Non-Functional Requirements

*   **Security & Privacy**: every request passes `can()`; anything outside the
    caller's scope returns 404. Notes and Giving values never appear in logs.
    The development person picker exists only in the `dev` environment. In any
    other environment every page answers "sign-in is not ready yet" until intent
    001 lands, so real members' data can never be reached through the stub.
*   **Performance**: one member's journey is at most a few hundred events.
    Replaying them on each request is within Workers CPU limits, and there's no
    cache in v1.
*   **Rollout & Rollback**: deployed with `wrangler` to the `dev` environment
    only, until intent 001 is done. Rollback means redeploying the previous
    Worker version (`wrangler rollback`). D1 schema changes only add tables or
    columns; nothing is dropped.
*   **Backups**: D1 Time Travel gives point-in-time restore (30 days on paid
    plans, 7 on free). In addition, run `wrangler d1 export` before every schema
    migration and before launch. Test a restore into a scratch database once,
    before real data goes in.
*   **Address privacy**: the account's `workers.dev` subdomain contains the
    developer's name. Before sharing links, either change the account
    subdomain in the dashboard or put the Worker on a custom domain.

## Detailed Implementation Plan

### Stack (decided 2026-10-28)

*   **Runtime**: Cloudflare Workers, Rust compiled to WebAssembly with the
    `worker` crate (`workers-rs`), using its built-in `Router`.
*   **Database**: Cloudflare D1 (SQLite), via the `worker` crate's D1 bindings.
    Schema changes are managed with `wrangler d1 migrations`.
*   **HTML**: `askama` templates, compiled into the binary.
*   **Catalogue**: a TOML file embedded at build time (Workers have no
    filesystem), parsed with `serde` + `toml`.
*   **Testing**: all business rules live in a plain Rust library tested with
    `cargo test` on the developer's machine, with no Worker runtime. The Worker
    is checked with a smoke script against `wrangler dev --local`.

### Repository layout

```text
Cargo.toml                      workspace
crates/journey-core/            pure rules: no Worker, no database
crates/web/                     the Worker: routes, D1 store, templates, actor stub
catalogue/catalogue.toml        areas, activity types, stage rules, cycle
migrations/0001_init.sql        D1 schema
wrangler.toml                   Worker + D1 binding, dev/production environments
tests/smoke.sh                  end-to-end checks against wrangler dev --local
```

### Target Files to Create/Modify

#### 1. `Cargo.toml` (Create)

*   **Type / Scope**: Cargo workspace.
*   **Proposed Changes**: Workspace with members `crates/journey-core` and
    `crates/web`, shared `[profile.release]` with `opt-level = "z"` and `lto =
    true` to keep the Worker small.

#### 2. `crates/journey-core/Cargo.toml` (Create)

*   **Type / Scope**: Rust library crate.
*   **Proposed Changes**: Dependencies `serde`, `toml`, `time` (dates only).
    No Worker or WebAssembly dependencies, so `cargo test` runs natively.

#### 3. `crates/journey-core/src/catalogue.rs` (Create)

*   **Type / Scope**: Catalogue types, parsing and validation.
*   **Proposed Changes**:
    *   Types: `Catalogue { cycle, areas, activity_types, giving_visible_to_cgl }`,
        `Area { id, name, order, verse, note, display: Stages | Count | Months,
        stages: [Option<Rule>; 4] }`, `ActivityType { id, area, label, hint,
        field: None | PickList(Vec<String>) | Text | Month, needs_confirming,
        retired }`.
    *   `Rule` is an enum: `Count{type, n}`, `Distinct{type, n}`,
        `Has{type, value}`, `AllOf(Vec<Rule>)`, `OneOf(Vec<Rule>)`.
    *   `Catalogue::parse(&str) -> Result<Catalogue, CatalogueError>`. It
        rejects: unknown area ids, rules that name unknown types, duplicate
        ids, a stage condition after an empty stage, and a `Months` area
        without a `Month` field type.

#### 4. `crates/journey-core/src/events.rs` (Create)

*   **Type / Scope**: Event model and replay.
*   **Proposed Changes**:
    *   `Event { id, item_id, kind, subject_id, actor_id, source, activity_type,
        value, occurred_on, recorded_at, requires_confirmation, note,
        request_key }`.
    *   `EventKind { Submitted, Confirmed, ChatRequested, Withdrawn, Voided }`.
    *   `ItemState { Pending, LetsChat, Counts, Withdrawn, Voided }`.
    *   `replay(&[Event]) -> Vec<Item>`, where `Item` carries its current state,
        the last chat note, who confirmed it, and who removed it and why.
    *   `next_state(state, kind) -> Result<ItemState, NotAllowed>` implements the
        state diagram in the Technical Plan. Any move not in the diagram is
        `NotAllowed` (e.g. confirming a withdrawn item).

#### 5. `crates/journey-core/src/journey.rs` (Create)

*   **Type / Scope**: Stage and display calculations.
*   **Proposed Changes**:
    *   `area_view(area, counting_items, catalogue) -> AreaView`, where
        `AreaView = Stages{stage, next_step, progress_text} |
        Count{label, n} | Months{months} | Later`.
    *   Stage = highest stage *k* where the conditions for stages 1..=k are all
        met. `Distinct` compares values case-insensitively with spaces trimmed.
    *   `giving_months(items, cycle) -> BTreeSet<YearMonth>`.
    *   `last_updated(events) -> Option<timestamp>`: the latest `recorded_at` of
        any `Submitted` event for the member.
    *   Every function takes the cycle as an argument.

#### 6. `crates/journey-core/src/access.rs` (Create)

*   **Type / Scope**: Permission matrix.
*   **Proposed Changes**:
    *   `Actor { person_id, role: Member | Cgl }`,
        `Scope { cgl_of: Option<PersonId>, members_of_actor: Vec<PersonId> }`
        (passed in by the Worker from `cg_memberships`).
    *   `Action { ViewJourney, ViewGiving, Log, Withdraw, Void, Confirm, Chat }`.
    *   `can(actor, scope, action, subject_id, item: Option<&Item>) -> bool`,
        exactly as in the Technical Plan's table.
    *   `ViewGiving` for a CGL follows `catalogue.giving_visible_to_cgl`.
        **Default `false` (only the member sees their Giving)** until the open
        question is answered.

#### 7. `crates/journey-core/src/lib.rs` (Create)

*   **Type / Scope**: Module exports.
*   **Proposed Changes**: Re-exports of the four modules above. No other logic.

#### 8. `crates/journey-core/tests/worked_examples.rs` (Create)

*   **Type / Scope**: Unit tests (the first tests, written before the code).
*   **Proposed Changes**: Each test builds events in memory and checks the result:
    *   Word: 1 gospel + 2 verses → stage 1. 4 gospels + 4 verses → stage 2.
        The same verse logged twice counts once.
    *   A pending verse doesn't count, and counts once confirmed.
    *   A CGL-entered verse counts immediately.
    *   "Let's chat" stays pending, and confirm-all skips it.
    *   Withdraw only works on pending items entered by the member.
    *   A voided entry stops counting and stays in the history.
    *   Flipping `needs_confirming` in the catalogue doesn't change items that
        were already logged.
    *   Good Works one-of: 1 BC project + 2 events → stage 3.
    *   Equipping stops at stage 2 (stage 3 is empty, "being defined").
    *   Giving: months Jan, Mar, Oct → those three months, no stage. The same
        month logged twice appears once.
    *   Access: another member, a CGL of another CG, and a former CGL are each
        refused for every action. The member's own CGL can't see Giving while
        the flag is `false`.
    *   A catalogue with a rule naming an unknown type fails `parse`.
*   These tests are added to `.claude/protected-paths` once committed.

#### 9. `catalogue/catalogue.toml` (Create)

*   **Type / Scope**: Seed data.
*   **Proposed Changes**:
    *   **Cycle**: 2026-01-01 to 2026-12-31.
    *   **10 areas** from the domain doc §1, with verse "TBD" for each.
    *   **Activity types**, as in the prototype: gospel (pick-list,
        `needs_confirming`), verse (text, `needs_confirming`), book, baptised,
        served (CG/Zone/Sunday Service), begin and begin-taught (Begin 1–4),
        pnp, equipping lesson, beyond, missions trip, good-works event, BC
        project, invite, and `gave` (Month).
    *   **Stage rules** transcribed from domain §2. Display modes: Prayer
        `Count`, Giving `Months`.
    *   **Notes**: the "being finalised" note on Membership, Serving, Equipping,
        Missions and Evangelism.
    *   `giving_visible_to_cgl = false`.
    *   A test in item 8 parses this file, so a broken catalogue fails the build.

#### 10. `migrations/0001_init.sql` (Create)

*   **Type / Scope**: D1 schema.
*   **Proposed Changes**:
    *   `people(id TEXT PK, name TEXT NOT NULL, role TEXT CHECK(role IN
        ('member','cgl')))`
    *   `cgs(id TEXT PK, name TEXT NOT NULL)`
    *   `cg_memberships(person_id, cg_id, kind CHECK(kind IN ('member','cgl')),
        from_date TEXT NOT NULL, to_date TEXT NULL)`
    *   `events(...)` with the fields from Technical Plan §2, plus a
        `UNIQUE(request_key)` index, an index on `(subject_id, recorded_at)`
        and an index on `item_id`.
    *   No `UPDATE` or `DELETE` is ever issued against `events`.
    *   A short seed for the `dev` environment (`migrations/dev_seed.sql`): one
        CG, one CGL, five members.

#### 11. `crates/web/Cargo.toml` (Create)

*   **Type / Scope**: Worker crate (`crate-type = ["cdylib"]`).
*   **Proposed Changes**: Dependencies `worker` (with the `d1` feature),
    `askama`, `serde`, `journey-core` (path), `uuid` (with the `js` feature for
    randomness in Wasm). Built by `worker-build`.

#### 12. `crates/web/src/lib.rs` (Create)

*   **Type / Scope**: Worker entry point and routes.
*   **Proposed Changes**:
    *   `#[event(fetch)]` builds a `Router` with the routes in Technical Plan §5.
    *   Each handler follows the same steps:
        1. `actor::resolve(req, env)`
        2. `store::scope(actor)`
        3. load the subject's events
        4. `journey_core::can(...)` (404 if refused)
        5. render, or for POST: write, then redirect `303` to the page the
           user came from, with a one-line message in a short-lived cookie.
    *   The catalogue is parsed once per Worker instance from the embedded TOML.

#### 13. `crates/web/src/store.rs` (Create)

*   **Type / Scope**: The only module that talks to D1.
*   **Proposed Changes**:
    *   `events_for_subject(id)`, `events_for_cg_queue(cgl_id)`,
        `scope(actor)`, `members_of(cgl_id)`, `last_updated_for(members)`.
    *   `append(event, expected_count)`. D1 has no interactive transactions, so
        each write is a single conditional insert: `INSERT … SELECT … WHERE
        (SELECT COUNT(*) FROM events WHERE item_id = ?) = ?expected_count`.
        If a concurrent event got there first, 0 rows are inserted and the user
        sees "this item has already changed".
    *   A repeated `request_key` is treated as success, with no second insert.
    *   Confirm-all is one D1 `batch` of such conditional inserts.

#### 14. `crates/web/src/actor.rs` (Create)

*   **Type / Scope**: Temporary "who is asking" stub.
*   **Proposed Changes**:
    *   If the Worker variable `DEV_ACTOR_PICKER` is `"on"`, the actor comes
        from a `dev_person` cookie, set by a small picker shown at the top of
        every page, as in the prototype.
    *   Otherwise every request gets a page saying "sign-in is not ready yet".
    *   Intent 001 replaces this file.

#### 15. `crates/web/templates/*.html` (Create)

*   **Type / Scope**: `askama` templates.
*   **Proposed Changes**:
    *   `base.html` (inline CSS from the prototype, the disclaimer on first
        visit, and the footer "only you and your CGL can see this").
    *   `member_home.html` (area cards, **Log** button).
    *   `cgl_home.html` (**To confirm** grouped by member with Confirm / Let's
        chat / Confirm all; member list by name with last updated).
    *   `log.html` (activity grouped by area → detail field → date → Save; a
        hidden `request_key`).
    *   `area.html` (entries with state chips, "added by", Withdraw / Remove).
    *   `member.html` (a CGL's view of one member plus **Log for [name]**).
    *   All wording follows `pastoral-tone`.

#### 16. `wrangler.toml` (Create)

*   **Type / Scope**: Worker configuration.
*   **Proposed Changes**:
    *   `name = "brighton-journey"`, `main = "build/worker/shim.mjs"`, build
        command `worker-build --release crates/web`.
    *   A `[[d1_databases]]` binding `DB`.
    *   `[env.dev]` sets `DEV_ACTOR_PICKER = "on"` with its own D1 database.
    *   The default (production) environment doesn't set it.

#### 17. `tests/smoke.sh` (Create)

*   **Type / Scope**: End-to-end check.
*   **Proposed Changes**: Against `wrangler dev --local --env dev` with the dev
    seed applied, it uses `curl` with `dev_person` cookies to run CUJs 1–7:
    *   Log PnP → it appears on the Prayer card.
    *   Log a verse → it's pending and appears in the CGL's queue.
    *   Confirm → it counts.
    *   Log giving twice in the same month → one tick.
    *   Void → it's crossed out.
    *   The CGL logs for a member → "added by".
    *   Another member's area page → 404.
    
    The script exits non-zero on the first failure.

#### 18. `.gitignore` (Modify)

*   **Proposed Changes**: Add `target/`, `build/`, `.wrangler/`, `node_modules/`.

#### 19. `docs/domain/brighton-journey.md` (Modify)

*   **Type / Scope**: Anchor doc, proposed changes pending owner sign-off.
*   **Proposed Changes**:
    *   **§1**: Giving is not pro-rated and is not verifiable.
    *   **§2**: Giving has no stages ("logged as months given; no amounts or
        percentages"). Add "Stage rules are built from: count, distinct count,
        all-of, one-of, yes/no".
    *   **§4**: Pro-rating now applies to Prayer only.
    *   **§5**: stage decrease applies to Prayer only.
    *   **Q5**: closed by this decision.
    *   Add a change log entry.

#### 20. `docs/product-brief.md` (Modify)

*   **Type / Scope**: Anchor doc, pending owner sign-off.
*   **Proposed Changes**:
    *   Capability 2: "Pro-rated tracking for prayer". Giving is logged as
        months given, without amounts.
    *   Capability 4: replace "group-level averages" and "areas to improve"
        with the agreed wording: no comparison between members, "areas to
        grow", and the member list with "last updated".
    *   Add the guiding principle under *Guiding principles*.

#### 21. `work/004-activity-log-and-confirmation/intent.md` (Modify)

*   **Proposed Changes**:
    *   Move Giving from Out of scope to Desired outcome, as "I gave this month,
        no amounts, no stage".
    *   Add goal 9 (CG time is the trigger).
    *   Keep status as is until the product owner accepts it.

#### 22. `work/006-pro-rated-tracking/intent.md` (Modify)

*   **Proposed Changes**: Narrow it to Prayer only, and note that Giving was
    removed by design 004.

#### 23. `work/README.md` (Modify)

*   **Proposed Changes**: Update the 004 and 006 rows. Note that 004's spec is
    `docs/designs/004-activity-log.md`.

#### 24. `docs/designs/SITEMAP.md` (Modify)

*   **Proposed Changes**: Register `004-activity-log.md` (draft, intent 004).

#### 25. `CLAUDE.md` (Modify)

*   **Proposed Changes**: Fill in the *Stack* section:
    *   Install: `rustup target add wasm32-unknown-unknown && cargo install worker-build`
    *   Dev server: `npx wrangler dev --local --env dev`
    *   Test: `cargo test -p journey-core && tests/smoke.sh`
    *   Lint: `cargo fmt --check && cargo clippy --all-targets -- -D warnings`
    
    Note that the stack was chosen in design 004, ahead of 001.

#### 26. `.claude/skills/scoring-domain/SKILL.md` and `.claude/skills/privacy-rbac/SKILL.md` (Modify)

*   **Proposed Changes**:
    *   scoring-domain: Giving has no stage and is never confirmed. Prayer is a
        count until 006.
    *   privacy-rbac: the CGL doesn't see Giving unless
        `giving_visible_to_cgl` is turned on, and there are no views above the
        CGL.

### Order of work

1.  Make the doc changes (items 19–26) as proposals.
2.  Write `journey-core` tests (item 8) and the catalogue (item 9) first, then
    write the code that makes them pass (items 3–7).
3.  Write the migration and dev seed (item 10), then the Worker store and actor
    stub (items 13–14).
4.  Templates and routes (items 12, 15), then the smoke script (item 17).
5.  Deploy to the `dev` environment only.

### Verification Plan

*   **Compilation/Build**: `cargo build -p journey-core` and `worker-build --release crates/web`
*   **Unit Tests**: `cargo test -p journey-core`. Every worked example in item
    8 must pass.
*   **Static Analysis & Linting**: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`
*   **Test Coverage Requirement**: every branch of `next_state`, `can` and the
    five rule kinds is exercised by at least one test.
*   **E2E/Integration**: `tests/smoke.sh` against `wrangler dev --local --env
    dev` passes CUJs 1–7. Check CUJ 8 by hand on a phone with three people.

--------------------------------------------------------------------------------

*Drafted with EGM*
