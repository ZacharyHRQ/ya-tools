# 017 – Super Admin / Zone leader role (Huiting): zone view, verification, accounts

**Status:** building (accepted 2026-12-13; anchor docs updated)
**Originator:** developer, for the YA zone leader · **Product owner:** Accepted (2026-12-13) · **Date:** 2026-12-13
**Absorbs:** intent 010 (Admin).

## Problem

1. **CGLs' own verifiable milestones are not verified.** A member's memory verse waits for their CGL, whereas a CGL's own counts immediately.
2. **Accounts and CGs have no in-app owner.** Adding people, assigning CGLs, moving members between CGs, and deactivating accounts require manual SQL today.
3. **Zone oversight.** The YA zone leader (Huiting) needs to view all YA CGs (one CG at a time, without CG-vs-CG rankings) and verify CGLs' own milestones.

## Desired outcome

A third role, **Super Admin / Zone leader** (`Role::SuperAdmin`, Huiting):

1. **See the zone.** Overview of all CGs (alphabetical, CGL names, active member count, 30-day engagement rate) and drill-down per CG (`/zone/cgs/:id`) with member list, CG focus, CG trend, and CG by category dot strips.
2. **Verify CGLs.** Verifiable milestones a CGL logs for themselves (`source = 'member'`) wait in Huiting's "To confirm" queue, while Huiting's own entries (`source = 'admin'`) count immediately.
3. **Manage accounts & CGs.**
   - Super Admin: create CGs, add people, edit name/email/role, move CG assignments, activate/deactivate accounts across the zone. Every admin action appends to `admin_audit_log`.
   - CGL: add or deactivate members in their own CG only.
   - Inactive accounts are excluded from CG lists, group stats, and login.
4. **Privacy preserved.** Giving (`giving_visible_to_cgl = false`) and private reflections stay strictly member-only. All member/CGL requests to `/admin` or `/zone/*` return `404`.
