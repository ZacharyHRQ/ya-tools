---
name: scoring-domain
description: Use when working on categories, stages, points, verification, pro-rating, radar charts, insights (strengths / areas to improve), cumulative progress, or group averages.
---

# Scoring domain

**Read `docs/domain/brighton-journey.md` before any scoring work.** It is the
single source of truth. Never contradict it; never fill one of its TBDs with a
guess — ask, or leave the TBD in place and list it as an open question.

## Rules

- Derive points, stages, %, charts, and insights from the append-only
  activity + verification log. Never store a mutable score as truth.
- Pending, withdrawn or voided items count for nothing. There is no
  "rejected" state (domain §3).
- Giving never has amounts: only the months a member gave, never confirmed.
  Its stages come from the share of months given since joining (thresholds
  TBD, domain Q5).
- Per cycle and pro-rated: PnP, months given, Equipping lessons. Everything else
  counts whenever it happened (domain §6).
- Prayer is shown as a count of PnP until pro-rating (intent 006) is decided.
- Overall stage = lowest stage reached in every area (domain §5).
- No rankings and no "below average" markers. Group averages and the per-area
  box plot are CGL-only; members see only the shared CG focus in words.
- Categories, stages, verses, targets, and cycle dates are seed data generated
  from the domain doc — not constants in code.
- Scoring logic lives in one pure, unit-tested module. The worked examples in
  the domain doc (section 7) are its first tests.
- If implementation reveals a gap in the domain doc, stop and raise it; the doc
  is updated (with owner approval) before the code.
