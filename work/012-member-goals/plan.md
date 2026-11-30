# 012 – Plan

**Status:** approved 2026-11-18 (developer) · **Spec:** `docs/designs/012-member-goals.md`

1. **Tests first:** `crates/journey-core/tests/goals.rs`.
2. **Core:** `crates/journey-core/src/goals.rs` (`Horizon`, `GoalEvent`,
   `Goal`, `replay_goals`).
3. **Migration:** `migrations/0003_goal_events.sql`.
4. **Store:** `goal_events` and `append_goal_event`.
5. **Web:**
   - Routes: `GET`/`POST /goals` and `POST /goals/{id}/{done|let-go}`.
   - `goal_rows` builds the lists. The journey page shows "Your goals".
   - Templates: `goals.html` and `goal_list.html`.
6. **Checks:** core tests and smoke (goals block).
