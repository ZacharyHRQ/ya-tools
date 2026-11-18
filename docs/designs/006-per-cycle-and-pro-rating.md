# 006 – Per-cycle areas and pro-rating

**Status:** accepted 2026-11-18 by the developer as product owner (no Goldfish review, as with design 004)
**Intent:** `work/006-pro-rated-tracking/intent.md`
**Anchors:** domain §4 (pro-rating), §6 (per cycle vs carry over), both
proposed 2026-11-18 from the team answers of 2026-11-17.

## 1. Decisions on the intent's open questions

Taken by the developer as product owner on 2026-11-18. Each one is easy to
change later because it lives in one function or in catalogue data.

| # | Question | Decision |
|---|---|---|
| 1 | Giving thresholds | **Not decided.** Giving stays months-only in this build. The months shown start from when the member joined. Stages follow once domain Q5 is answered. |
| 2 | Target so far, or whole remaining cycle | **Whole remaining cycle**, the candidate formula in domain §4. A stage is reached when the cycle's scaled target is met, not "on track today". |
| 3 | Granularity | **Days.** |
| 4 | Join date | The member's **earliest CG membership `from_date`**, which is set by whoever adds the member. Members added at launch are backdated to the cycle start (sheet: "backdate to Jan 2026"). No membership: the cycle start. |
| 5 | Late joiners | No minimum period. Any scaled target is **at least 1**. |
| 6 | Equipping stage 3 across cycles | **Not decided.** Stage 3 stays "still being defined" (domain Q12). |
| 7 | Rounding | **Round up** (`ceil`), at least 1. |

## 2. Rules

### 2.1 Per cycle vs carry over

Each activity type has `per_cycle` (default `false`) in the catalogue. Seed
values: `pnp`, `gave` and `lesson` are per cycle. All others carry over.

When counting for a cycle:
- A **per-cycle** item counts only if `cycle.start ≤ occurred_on ≤ cycle.end`.
- A **carry-over** item counts if `occurred_on ≤ cycle.end`. Anything logged
  later belongs to a later cycle.

Pending, withdrawn and voided items still count for nothing.

### 2.2 Pro-rated targets

A `count` rule on a per-cycle type is pro-rated. Its `n` becomes:

```
start       = max(joined, cycle.start)
active_days = (cycle.end − start) + 1          // inclusive; 0 if start > cycle.end
cycle_days  = (cycle.end − cycle.start) + 1
target      = max(1, ceil(n × active_days / cycle_days))     // n = 0 stays 0
```

`distinct` and `has` rules are not pro-rated. No seed rule uses them on a
per-cycle type.

Example, cycle 2026-01-01 to 2026-12-31 (365 days), Equipping stage 2 (`n = 3`):

| Joined | Active days | Target |
|---|---|---|
| 2026-01-01 or earlier | 365 | 3 |
| 2026-07-01 | 184 | 2 |
| 2026-12-01 | 31 | 1 |

### 2.3 Showing the scaled target

A stage's `next_step` may contain `{n}`, replaced with the stage's scaled
target, and `{s}`, replaced with `s` unless the target is 1. Example: `"Attend
{n} Equipping lesson{s}"` gives "Attend 2 Equipping lessons" for a July
joiner. The target comes from the first pro-rated `count` in the stage's rule.

On a staged area with a per-cycle type, when the member joined after the cycle
start, the card adds: "Targets are scaled to when you joined in July, so
joining partway through is fair." (`pastoral-tone`).

### 2.4 Giving

Still months given, no stages. The month ticks start from the month the
member joined, or the cycle start if that's later.

## 3. Interfaces

`journey-core`:
- `ActivityType.per_cycle: bool`.
- `pro_rated(n, cycle, joined) -> usize`.
- `area_view_for(catalogue, area_id, items, cycle, joined) -> Option<AreaView>`.
- `area_view(...)` stays and means "joined at the cycle start" (full targets).
- `Area::is_pro_rated(&Catalogue) -> bool`: the area has stages and uses a
  per-cycle type.

`web`:
- `Store::joined_on(member_id) -> Option<Date>`.
- The journey page passes the join date to `area_view_for` and to the Giving
  month ticks.

No schema change: `cg_memberships.from_date` already exists.

## 4. Not in this build

- **Prayer stages** (1 / 3 / 8 / 10 PnP, pro-rated). The engine supports them,
  but the protected worked-examples tests pin Prayer as a plain count. When the
  owner unprotects those tests, the change is catalogue data plus two
  assertions. See `work/006-pro-rated-tracking/plan.md` step 6.
- Giving stages (Q5), Equipping stage 3 (Q12).
- ~~Logging dates before the cycle start for carry-over types.~~ **Done
  2026-11-18:** carry-over types accept any date from 1950 up to today, and
  the form says "It counts whenever it happened, so an earlier date is fine."
  Per-cycle types stay inside the cycle.
- Cycle rollover (010).

## 5. Tests

New file `crates/journey-core/tests/pro_rating.rs`, written before the code:
- `pro_rated` for day-one, mid-cycle, late, after-cycle and `n = 0`.
- Equipping stage for a day-one and a July joiner with the same 2 lessons.
- `{n}` / `{s}` in the next step.
- Carry-over: a Good Works event dated before the cycle counts; one after the
  cycle end doesn't.
- Per-cycle: an Equipping lesson dated before the cycle doesn't count.
- `is_pro_rated` is true for Equipping and false for Word.

The existing worked examples must pass unchanged.
