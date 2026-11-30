# PR Review Guide

Claude's PR review runs these passes in order. Findings inform the code owner;
they never approve or block on their own.

The same four passes also drive the automated PR-Agent review
(`scripts/pr-review.sh` + `.pr_agent.toml`). Its comments carry the same
severity labels and the same "inform, never block" rule.

## Pass 1 – Privacy & authorization (highest priority)

- Can any endpoint, query, or export return another member's data to a member?
- Can a CGL read or edit members outside their assigned CG?
- Is authorization enforced server-side, with a test proving denial?
- Are passwords hashed; are credentials or personal data absent from logs and diffs?

## Pass 2 – Scoring correctness

- Does the change match `spec.md` and the `scoring-domain` skill?
- Do unverified milestones count toward anything? (They must not.)
- Is pro-rating computed from join date and cycle dates stored as data?
- Are points/stages derived from the activity log rather than mutated in place?
- Are tie-breaks for strengths / areas-to-improve deterministic?

## Pass 3 – Pastoral tone

- Any ranking, leaderboard, comparison between members, or "score of faith" language?
- Is copy encouraging rather than judgmental (e.g. "areas to grow", not "failing")?

## Pass 4 – General bugs

Logic errors, unhandled states (empty CG, new member with no data), date/timezone issues.

## Severity

- **Critical** – data leak across members/CGs, auth bypass, wrong scores shown.
- **Major** – spec mismatch, missing test for a requirement, tone violation in UI.
- **Minor** – edge case, unclear naming.
- **Nit** – style. Cap at 3 nits per review.
