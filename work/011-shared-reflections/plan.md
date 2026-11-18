# 011 – Plan

**Status:** approved 2026-11-18 (developer) · **Spec:** `docs/designs/011-shared-reflections.md`

1. **Migration:** `migrations/0002_reflection_shares.sql`.
2. **Store:** `share_reflection` and `shared_items`.
3. **Web:**
   - In `lib.rs`: `log` takes a `Reflection { text, share }` and writes the
     share row after inserting the entry. Add the `/cg` page and the "Our CG"
     tab. The area page and My log show the shared state.
   - The CGL sees a reflection only when it's shared.
4. **Templates:** `log_form.html` (the choice), `cg.html`, and `area.html`
   and `mylog.html` (icon and label). Update the `guide.html` wording.
5. **Checks:** smoke (shared reaches the CG; private stays private).
