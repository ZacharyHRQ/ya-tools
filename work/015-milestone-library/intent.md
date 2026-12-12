# 015 – Library: milestone stages, memory verses, books to read

**Status:** accepted 2026-11-30 by the developer as product owner: follow `Milestone Library.docx` (the team's latest). Per-year counting split out to intent 016.
**Originator:** ministry team (`Milestone Library.docx`, 2026-11-30) · **Product owner:** TBD (developer acting) · **Date:** 2026-11-30
**Source:** `docs/source/2026-11-30-milestone-library/Milestone Library.docx` (`.txt` next to it)

## Problem

Members can see one area's rubric at a time (the guide's "Category rubrics"
and each area page). They can't easily answer "what does Stage 2 look like
across my whole walk?", find the memory verses in one place, or see which Bible
books count toward Growing in Word. Today the "library books" in Stage 3–4 are
free text. Nobody has written down which books count.

## Desired outcome

A **Library** with three sections (from the source doc):

1. **Milestone stages.** On mobile, four stage cards in a 2×2 grid. Each card
   shows the stage's full name and one line on its focus. Tapping a card opens
   that stage, which lists all 10 areas with the area name in bold and a short
   "what to expect" line.
2. **Memory verses.** Each area's verse with its reference, plus a
   **Graduation** verse (Psalm 23:6) for moving on to BA.
3. **Books to read.** The four Gospels, then the "Library list" (Proverbs,
   Exodus, Joshua, Acts, Romans). Members choose at least two of these for
   Stage 3 and at least three for Stage 4.

All text is catalogue data (CLAUDE.md: stages, verses and categories are data).
The Library reads from the catalogue that scoring uses, so the two can't
disagree.

## How the source lines up with the domain doc (`brighton-journey.md` §2)

Matches as written: Growing in Word counts, Serving, Mentoring, Prayer counts
(1/3/8/10), Equipping, Missions, Evangelism Stage 4.

**Differed. Resolved 2026-11-30: the Library doc wins; `brighton-journey.md` updated to match:**

| # | Area / item | Domain doc before | Library doc | Decision |
|---|---|---|---|---|
| D1 | Stage names | 1 *Getting Started*, 2 *Growing in Devotion and Service* | 1 *Starting Out*, 2 *Growing in Devotion* (the names from the 2026-10-27 sheet) | Library names |
| D2 | Stage 4 line | "Help others follow Jesus and equip them to disciple others too." | "Help others grow in faith and teach what you have learnt!" | Library line |
| D3 | Membership | Yes/no baptised, outside the stages and overall stage (Q3, Q11) | Staged: Stage 1 "No baptism requirement", Stages 2–4 "Be baptised" | Staged as the Library says; **still out of overall stage** |
| D4 | Giving S2 | 3 entries **or** 5–9% | 5–9% | 5–9% or higher ("3 times" dropped). **Corrected 2026-12-04: 5–7%** |
| D5 | Giving S3 | 5–9% | "5%–7%" (inside the 5–9% band, and below Stage 2; likely a typo) | Typo: 5–9% or higher, same as S2. **Corrected 2026-12-04 by the team: 7–9%** |
| D6 | Giving / Prayer / Equipping wording | All-time counts; cycles dropped 2026-11-27 | "average … during the year", "during the year" | Count per year → **intent 016** |
| D7 | Good Works S3 | 2 events **or** 1 BC project | 3 events **or** 1 BC project (same as S4) | 3 events or 1 BC project |
| D8 | Evangelism S3 | Invite 3 **or** 1 invitee joined a CG | "Invite three friends. One friend you invited signs up as a CG member." (reads as **and**) | **And** |
| D9 | Library books | "≥2 / ≥3 library books of the Bible of choice"; `book` is free text | A fixed list of 5 books | Fixed list; old free-text entries keep counting |
| D10 | Memory verses | 10 area verses (incl. Equipping 2 Tim 3:16–17, Missions Matt 28:19–20, Evangelism Rom 10:14–15) | 7 area verses + Graduation; no Equipping, Missions or Evangelism verse | Library shows the doc's 8 verses; area grounding verses stay |
| D11 | Psalm 119:105 text | Area verse matches the source; quiz uses "a lamp for my feet, a light on my path" | "a lamp to my feet and a light to my path" | Library wording, quiz too |

## Affected users

Members and CGLs (read-only; nothing here is private or per-person).

## Affected systems

- `catalogue/catalogue.toml`: per-stage card line, per-stage per-area "what
  to expect" text, Graduation verse, books list. If D9 is accepted, `book`
  changes from free text to a pick.
- `journey-core` catalogue loader and validation (book list must match the
  `book` options).
- `crates/web`: a Library page or pages and templates. A nav entry, or a link
  from the guide (Q2).
- `docs/domain/brighton-journey.md`: whichever of D1–D11 the owner accepts.

## Constraints

- `pastoral-tone`: stages are points on a road, not ranks. Stage cards describe
  what each stage is about. They never say "you are behind".
- The Library describes the journey. It does not show the viewer's own progress
  (that stays on My journey). No per-person data, so no RBAC change.
- Mobile first: 2×2 grid on phones, readable at 16px gutters.
- Changing `book` to a fixed pick must not drop entries members already logged
  (append-only log; Q4).

## Out of scope

- Logging from the Library (it links to Log at most).
- Verse text in other translations, audio, or reading plans.
- Changing the quiz (beyond fixing D11 if accepted).

## Decisions (2026-11-30, product owner)

1. D1–D11: follow the Library doc (table above). D6 is its own intent (016)
   because it reverses the 2026-11-27 all-time decision.
2. **Where it lives:** a **Library** tab replaces the Quiz tab, for members
   and CGLs. Inside it: Stages · Memory verses · Books · Quiz.
3. **Memory verses vs Quiz:** the quiz stays its own set (it also has
   general memory verses); the Library lists the doc's 8 verses.
4. **Books logged before the list** keep counting (the log is append-only).
5. Books are not confirmed by a CGL (domain Q7 unchanged).
6. **Graduation verse:** Library only for now.

## Open questions

None blocking 015. Per-year questions (domain Q13–Q15) belong to 016.

## Acceptance

- [x] D1–D11 resolved; `brighton-journey.md` updated (2026-11-30)
- [x] Questions 2–6 decided
- [ ] Ministry team sign-off on the domain doc changes (does not block the spec)
