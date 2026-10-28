# 001 – Auth & roles

**Status:** draft
**Originator:** TBD · **Product owner:** TBD · **Date:** 2026-10-26

## Problem

Members are sharing personal spiritual progress. If one member can see another's
data, or a CGL can see members outside their CG, trust in the app — and in the
discipleship relationship — is broken. We need simple login and strict,
role-based access from day one.

## Desired outcome

- Members and CGLs log in with a username and password.
- Members can view and edit only their own profile and progress.
- CGLs can view all members assigned to their CG, see aggregated stats, and
  edit or log progress on a member's behalf (recorded as such).
- Access rules are enforced server-side and proven by tests.
- A tech stack is chosen and recorded in `CLAUDE.md` (decided in spec.md).

## Affected users

Members / Mobs, CGLs, and whoever administers accounts.

## Affected systems

Authentication, sessions, user/CG data model, every API that returns member data.
Hosting choice (TBD).

## Constraints

- Simple username + password (no SSO required).
- Must follow the `privacy-rbac` skill.
- Low running cost; maintainable by a small volunteer team.
- Mobile-friendly — most members will use phones.

## Out of scope

- Profile editing UI and disclaimer (intent 003).
- Social login, MFA (may revisit).

## Open questions

1. Is **Mobs** the same as Member, or does it differ in any permission?
2. Is there an **Admin** role (create CGs, assign CGLs, reset passwords, run cycle
   rollover)? Or does a developer do these directly?
3. How are accounts created — self sign-up with a CG code, or created by CGL/admin?
4. Password reset — via CGL/admin, or self-service (needs email)?
5. Can a person be both a CGL and a member (tracking their own progress)?
6. Can a CG have more than one CGL? Can a CGL lead more than one CG?
7. Roughly how many users in the first cycle? (Affects hosting choice.)
8. Any preferred stack or hosting, or existing church systems to fit with?

## Acceptance (to be accepted, this intent needs…)

- [ ] Questions 1–6 decided by the product owner
- [ ] Questions 7–8 answered so spec.md can choose a stack
