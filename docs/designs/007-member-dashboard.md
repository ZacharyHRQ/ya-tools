# 007 – Overall stage and shared CG focus

**Status:** accepted 2026-11-18 by the developer as product owner (no Goldfish review, as with designs 004, 006 and 008)
**Intent:** `work/007-member-dashboard/intent.md`
**Anchors:** domain §5 "Overall stage" and "Shared CG focus" (proposed 2026-11-18).

## 1. Decisions on the intent's open questions

| # | Question | Decision |
|---|---|---|
| 1 | Who sees the overall stage | **Both.** The member sees it on their journey, and the CGL sees it on that member's journey and next to their name on the Members tab. |
| 2 | Areas with undefined stages | **Don't hold anyone back.** A member who has reached every stage defined so far in an area counts as stage 4 there for the overall stage. |
| 3 | Minimum CG size for the focus | **4 members** (`FOCUS_MIN_MEMBERS`). Below that, members see no focus line. |
| 4 | Focus rule | The CG's average stage per area as a share of that area's defined stages. Up to 2 highest are "growing together in" and up to 2 lowest are "room to grow together in", never the same area. Ties keep catalogue order. If every area is level, there's no focus. |
| 5 | Unbaptised members capped at stage 1 (Q11) | **Not capped.** Only areas with stages count toward the overall stage. Membership (yes/no), Prayer (a count until it has stages) and Giving (months) are left out. |
| 6 | 9 or 10 areas (Q1) | Whatever the catalogue holds. Nothing in code depends on the count. |
| 7 | Only active members in the focus | **All** current members of the CG. |

## 2. Screens

- **Journey page** (member's own, and the CGL viewing a member): an
  "Overall stage" box showing **the same four stages as the guide** as a
  small road (revised 2026-11-18 from developer feedback).
  - Stages reached are filled, and the current one is marked "You're here"
    (or "Daniel is here").
  - At stage 0 a line reads "the first step is ahead. Reach stage 1 in every
    area to start the road."
  - The box links to the guide ("About the stages") and ends: "Your overall
    stage is your lowest stage across the areas, because growth is holistic.
    Each area is below."
  - The CGL's Members tab keeps the one-line "Overall: Stage 1 · Starting
    out".
- **Member's own journey:** a green "Your CG" box with "Growing together in:
  Word and Mentoring" and "Room to grow together in: Serving and Equipping".
  It shows no numbers and no names.
- **CGL Members tab:** each row reads "Overall: Stage 1 · Starting out · Last
  updated …". The "Your CG by area" section shows the same focus lines as
  members see, labelled as such.

## 3. Interfaces

`journey-core`: `overall_stage(catalogue, views)`, `cg_focus(groups,
members)`, `CgFocus`, `FOCUS_MIN_MEMBERS`. `web`: `Store::cg_mates`. The
focus is computed server-side, and only area names reach the page.

## 4. Tests

`tests/group.rs`:
- Overall stage across staged areas, with yes/no and count areas left out.
- Reaching every defined stage doesn't hold anyone back.
- The focus picks the strongest and thinnest areas, scaled by defined stages.
- No focus for a small CG or when everything is level.

Smoke: overall stage for member and CGL.
