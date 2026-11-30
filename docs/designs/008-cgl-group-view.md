# 008 – CGL group view: the CG by area

**Status:** accepted 2026-11-18 by the developer as product owner (no Goldfish review, as with designs 004 and 006)
**Intent:** `work/008-cgl-group-view/intent.md`
**Anchors:** product brief capability 4 (CG overview and per-area spread, CGL
only), proposed 2026-11-18 from the team answers of 2026-11-17.

## 1. Decisions on the intent's open questions

| # | Question | Decision |
|---|---|---|
| 1 | Box plot or something else | **Dot strip** per area: one unnamed dot per member at their stage (Start, 1–4), stacked, with the CG average as a dashed line. With 5–10 members and whole stages, a box plot collapses to a line. The dot strip shows the same spread and average. |
| 2 | Mean or median; who's included | **Mean** of stages (0–4), over every member the CGL leads today, including those with nothing logged. |
| 3 | Yes/no areas (Membership) | "**n of m · Baptised**" with the names under "Baptised" and "Not yet". No strip. |
| 4 | Areas with undefined stages | **Shown**, with a line "Stages 3–4 are still being defined." Members can't pass the first undefined stage, so the strip stops there naturally. |
| 5 | Order of names | **By name**, the same order as the members list. |

## 2. Screen

The CGL's **Members** tab, below the member list: a section "Your CG by area"
with the line "Who's where in each area, so you can see who might value a
check-in. Only you see this; members never see each other's progress."

One card per area, in catalogue order:
- **Staged areas:** the headline "CG average: stage 1.4", the dot strip, then
  first names per stage ("Stage 2 · Growing in devotion: Daniel, Priya"),
  with "First step ahead" last.
- **Membership:** as in §1.3.
- **Prayer** (until it has stages): "PnP attended this cycle" with "Daniel 5 ·
  Priya 2".
- **Giving:** only when `giving_visible_to_cgl` is on. Then "Months given this
  cycle" per member. It's off in the seed, so the card is left out.

Wording follows `pastoral-tone`: no "behind" or "catching up", and stage 0 is
"First step ahead".

## 3. Access

- The page already returns 404 to anyone who isn't a CGL.
- Data comes only from `self.led`: the members this CGL leads today, worked out
  server-side from `cg_memberships`. No other member's events are loaded.
- Each member is placed using their own join date (design 006), so late
  joiners are placed by their scaled targets.

## 4. Interfaces

- `journey-core::group_area(catalogue, area_id, members: &[GroupMember],
  items, cycle) -> Option<GroupArea>`. Pure, and it reuses `area_view_for` per
  member.
- `GroupArea::{Stages { by_stage, mean, defined }, YesNo { … }, Numbers { … }}`.
- `Store::joined_on_many(ids)`: one query.
- `views::strip(counts, mean)` lays out the SVG. It's server-rendered with no
  JavaScript.

## 5. Tests

`crates/journey-core/tests/group.rs`: members by stage and the mean;
undefined stages reported; a late joiner placed by scaled target; Membership
split; Prayer numbers; only each member's own items count; an empty CG or
unknown area gives `None`. Smoke: a member still gets 404 on `/members`.

## 6. Not in this build

Trends over time, the radar (009), the shared CG focus for members (007), and
each member's overall stage next to their name (007).
