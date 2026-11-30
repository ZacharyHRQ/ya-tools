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

1. Is **Mobs** the same as Member, or does it differ in any permission? *(Answered 2026-10-30: Mobs is a stage, not a separate role.)*
2. Is there an **Admin** role (create CGs, assign CGLs, reset passwords, run cycle rollover)? Or does a developer do these directly? *(Answered 2026-11-27: Admin-only account creation and CG/CGL management; CGLs do not manage accounts.)*
3. How are accounts created — self sign-up with a CG code, or created by CGL/admin? *(Answered 2026-11-27: Admin-only roster/account creation, paired with email sign-in so people enter their email to sign in — e.g. one-time login link or code.)*
4. Password reset — via CGL/admin, or self-service (needs email)? *(Answered 2026-11-27: Email sign-in eliminates or simplifies password resets; email-based flow scheduled for next pass.)*
5. Can a person be both a CGL and a member (tracking their own progress)?
6. Can a CG have more than one CGL? Can a CGL lead more than one CG?
7. Roughly how many users in the first cycle? (Affects hosting choice.)
8. Any preferred stack or hosting, or existing church systems to fit with? *(Stack chosen in 004: Cloudflare Workers + D1; monitoring added 2026-11-27.)*

## Acceptance (to be accepted, this intent needs…)

- [ ] Email sign-in mechanism (magic link vs OTP code + email sender binding) & questions 5–7 decided for the next pass
- [x] Stack chosen (`workers-rs` + D1) and Admin-only account model settled
