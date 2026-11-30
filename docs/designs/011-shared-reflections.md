# 011 – Reflections: private or shared with the CG

**Status:** accepted 2026-11-18 by the developer as product owner (no Goldfish review). **The policy owner (pastor) still needs to sign off sharing with the whole CG** (product brief principle 2, proposed).
**Intent:** `work/011-shared-reflections/intent.md`

## 1. Decisions on the intent's open questions

| # | Question | Decision |
|---|---|---|
| 1 | Edit a shared reflection | **No editing.** To change one, the member deletes the entry and logs it again. |
| 2 | Member moves CG | Shared reflections are shown to the people **currently** in the author's CG, so they move with the member. |
| 3 | Withdrawn or deleted entry | **The reflection goes with it.** Deleting the entry is how a member stops sharing. |
| 4 | CGL hides a shared reflection | **No separate hide.** The CGL can talk to the member, who can delete it. Revisit if the pastor wants a CGL hide. |
| 5 | How long it's listed | **This cycle** (by the day it was logged). |

## 2. Behaviour

- **Log form** (a member logging for themselves): under the reflection, two
  choices, "Keep private: only you" (the default, pre-selected) and "Share
  with my CG: everyone in your CG can read it". A CGL logging for a member
  still can't attach a reflection.
- **New tab "Our CG"**, for members and CGLs: shared reflections from the
  viewer's CG this cycle, newest first, as "Samuel · Read a book of the Bible
  – Jonah · 18 Nov 2026" with the text. It's read-only, with no comments or
  reactions.
- **Area page and My log:** a shared reflection shows a people icon and
  "shared with your CG". A private one keeps the lock. The CGL now sees a
  member's reflection on their area page only when it's shared.
- **Guide:** "Only you can see it, unless you choose to share it with your
  CG."

## 3. Storage

Migration `0002_reflection_shares.sql` adds the `reflection_shares (item_id,
subject_id, recorded_at)` table, append-only through triggers. A row means
shared; no row means private. `Event` is unchanged, so the protected tests
and the replay logic are untouched. The share row is written after the
entry is inserted. If writing it fails, the reflection stays private, which
is the safe default.

## 4. Access

- A member reads shared reflections of the members of their current CG
  (`Store::cg_mates`).
- A CGL reads those of the members they lead (`self.led`).
- Nobody outside the CG can see them. Private reflections never leave their
  author.

## 5. Tests

Smoke:
- A shared reflection reaches another CG member and the CGL (the "Our CG" tab
  and the area page).
- A private one reaches neither.
