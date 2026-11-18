# 012 – Member goals

**Status:** accepted 2026-11-18 by the developer as product owner (no Goldfish review)
**Intent:** `work/012-member-goals/intent.md`

## 1. Decisions on the intent's open questions

| # | Question | Decision |
|---|---|---|
| 1 | CGL sees goals | **No.** Goals are private to the member, like reflections. A share option can follow if the pastor wants one. |
| 2 | Link a goal to an activity | **Free text only** for now. Goals never count toward stages. |
| 3 | A month goal carries over | **No.** After its month it's listed under "Earlier goals", never as "missed". |
| 4 | Limit on open goals | **None.** |

## 2. Behaviour

- **Journey page** (own only): a "Your goals" section with this month's and
  this year's goals. Each open goal has two buttons, "Done" and "Let it go".
  There's a link to "Set a goal" or "All goals".
- **`/goals`:** the form (text of up to 160 characters; "This month" or "This
  year"), then the current goals, then "Earlier goals" with done ones ticked.
  Goals the member let go aren't listed.
- Only the member who set a goal can close it, and only while it's open and
  current. Anything else gets 404.

## 3. Storage

Migration `0003_goal_events.sql` adds the `goal_events` table: set, done or
let_go, with horizon, period (`YYYY-MM` or `YYYY`), text and an optional area.
It's append-only through triggers. `journey-core::replay_goals` works out
each goal's state.

## 4. Tests

`tests/goals.rs`: periods; replaying to open, done or let go; only the member
can close, and only once; current means this month or this year.

Smoke:
- Set a goal and see it on home.
- The CGL can't see it.
- Someone else gets 404 on Done.
- Done shows ticked.
