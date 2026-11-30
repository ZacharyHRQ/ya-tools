#!/usr/bin/env bash
# Pre-push AI code review gate (Open Code Review — https://open-codereview.ai).
#
# Installed as .git/hooks/pre-push by scripts/install-hooks.sh. Reviews exactly
# the commits git is about to push and blocks the push when a finding at or
# above OCR_FAIL_ON (default: critical) is reported.
#
#   scripts/pre-push-ocr.sh --base origin/main --head HEAD   # manual run
#
# Bypass a single push:  git push --no-verify
# Knobs (environment):
#   OCR_FAIL_ON=critical|high|medium|low|none   severity that blocks (default critical)
#   OCR_EFFORT=low|medium|high                  review depth (default low)
#   OCR_TIMEOUT_MIN=<n>                         wall-clock cap in minutes (default 8)
#   OCR_STRICT=1                                block when the review itself fails
#   OCR_SKIP=1                                  skip the review
#   OCR_EXCLUDE=...                             comma-separated gitignore-style excludes

set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

ZERO="0000000000000000000000000000000000000000"
FAIL_ON="${OCR_FAIL_ON:-critical}"
EFFORT="${OCR_EFFORT:-low}"
TIMEOUT_MIN="${OCR_TIMEOUT_MIN:-8}"
EXCLUDES="${OCR_EXCLUDE:-target/**,**/node_modules/**,**/dist/**,.pr-agent-venv/**,**/*.lock}"

say() { printf 'ocr: %s\n' "$*" >&2; }

if [ "${OCR_SKIP:-0}" != "0" ]; then
  say "review skipped (OCR_SKIP is set)"
  exit 0
fi

if ! command -v ocr >/dev/null 2>&1; then
  say "review skipped — 'ocr' is not installed (npm i -g @alibaba-group/open-code-review)"
  exit 0
fi

BASE_ARG="" HEAD_ARG=""
while [ $# -gt 0 ]; do
  case "$1" in
    --base) BASE_ARG="${2:-}"; shift 2 ;;
    --head) HEAD_ARG="${2:-}"; shift 2 ;;
    -h|--help) sed -n '2,19p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) shift ;; # git passes <remote-name> <remote-url> as the first two args
  esac
done

# Collect the ranges git is pushing: "base<TAB>head<TAB>label".
ranges=()
if [ -n "$BASE_ARG" ]; then
  ranges+=("$BASE_ARG"$'\t'"${HEAD_ARG:-HEAD}"$'\t'"manual")
else
  while read -r local_ref local_sha remote_ref remote_sha; do
    [ -n "${local_ref:-}" ] || continue
    case "$local_ref" in refs/tags/*) continue ;; esac
    case "$local_sha" in *[!0]*) ;; *) continue ;; esac # ref deletion
    if [ "$remote_sha" != "$ZERO" ] && git cat-file -e "${remote_sha}^{commit}" 2>/dev/null; then
      base="$remote_sha" # already on the remote: review only the new commits
    else
      base=$(git merge-base "$local_sha" origin/main 2>/dev/null ||
             git merge-base "$local_sha" main 2>/dev/null || true)
      [ -n "$base" ] || base=$(git hash-object -t tree /dev/null)
    fi
    ranges+=("$base"$'\t'"$local_sha"$'\t'"$remote_ref")
  done
fi

if [ ${#ranges[@]} -eq 0 ]; then
  say "nothing to review"
  exit 0
fi

tmpdir=$(mktemp -d "${TMPDIR:-/tmp}/ocr-prepush.XXXXXX")
trap 'rm -rf "$tmpdir"' EXIT

jsons=()
block=0
idx=0

for r in "${ranges[@]}"; do
  IFS=$'\t' read -r base head label <<<"$r"
  label="${label#refs/heads/}"
  count=$(git rev-list --count "$base..$head" 2>/dev/null || echo 1)
  if [ "$count" -eq 0 ]; then
    say "$label: no new commits"
    continue
  fi

  files=$(git diff --name-only "$base" "$head" 2>/dev/null | wc -l | tr -d ' ')
  say "$label: $count commit(s), $files file(s) · effort=$EFFORT · blocks on $FAIL_ON"

  idx=$((idx + 1))
  out="$tmpdir/review-$idx.json"

  if ! ocr review --from "$base" --to "$head" \
        --format json --output "$out" \
        --effort "$EFFORT" --exclude "$EXCLUDES" \
        --timeout "$TIMEOUT_MIN" --audience human; then
    say "$label: review failed — try 'ocr llm test' to check the provider"
    if [ "${OCR_STRICT:-0}" = "1" ]; then block=1; fi
    continue
  fi

  if [ ! -s "$out" ]; then
    say "$label: review produced no results file"
    if [ "${OCR_STRICT:-0}" = "1" ]; then block=1; fi
    continue
  fi
  jsons+=("$out")
done

if [ ${#jsons[@]} -eq 0 ]; then
  [ "$block" -eq 0 ] && say "no review results — allowing push"
  exit "$block"
fi

gate=0
python3 - "$FAIL_ON" "${jsons[@]}" <<'PY' || gate=$?
import json
import sys
import textwrap

fail_on = sys.argv[1]
rank = {"critical": 0, "high": 1, "medium": 2, "low": 3, "info": 4}
threshold = rank.get(fail_on)

comments, incomplete = [], []
for path in sys.argv[2:]:
    try:
        with open(path) as fh:
            data = json.load(fh)
    except Exception as exc:
        print(f"ocr: could not read review output: {exc}", file=sys.stderr)
        continue

    manifest = data.get("manifest") or {}
    coverage = manifest.get("coverage") or {}
    state = manifest.get("terminal_state") or data.get("status") or "unknown"
    failed = coverage.get("failed") or []
    if data.get("status") != "complete" or state != "complete":
        incomplete.append(state)
    elif failed:
        incomplete.append(f"{len(failed)} file(s) unfinished")

    comments.extend(data.get("comments") or [])

seen, unique = set(), []
for c in comments:
    key = (c.get("path"), c.get("start_line"), c.get("content"))
    if key in seen:
        continue
    seen.add(key)
    unique.append(c)

unique.sort(key=lambda c: (
    rank.get(c.get("severity", "info"), 9),
    c.get("path") or "",
    c.get("start_line") or 0,
))

if incomplete:
    print(f"\nocr: review incomplete ({', '.join(sorted(set(incomplete)))}) — treat findings as partial",
          file=sys.stderr)

if not unique:
    print("\nocr: no findings", file=sys.stderr)
else:
    counts = {}
    for c in unique:
        sev = c.get("severity", "info")
        counts[sev] = counts.get(sev, 0) + 1
    tally = ", ".join(f"{n} {sev}" for sev, n in sorted(counts.items(), key=lambda kv: rank.get(kv[0], 9)))
    print(f"\nocr: {len(unique)} finding(s) ({tally})", file=sys.stderr)

    for c in unique:
        loc = f"{c.get('path')}:{c.get('start_line')}"
        end = c.get("end_line")
        if end and end != c.get("start_line"):
            loc += f"-{end}"
        print(f"\n  ── {loc}  [{c.get('severity', '?')} · {c.get('category', '?')}]", file=sys.stderr)
        body = " ".join((c.get("content") or "").split())
        for line in textwrap.wrap(body, 92)[:6]:
            print(f"     {line}", file=sys.stderr)
        suggestion = " ".join((c.get("suggestion_code") or "").split())
        if suggestion:
            print(f"     fix: {suggestion[:200]}", file=sys.stderr)

blocking = [c for c in unique if threshold is not None and rank.get(c.get("severity", "info"), 9) <= threshold]

if blocking:
    print(f"\nocr: push blocked — {len(blocking)} finding(s) at or above '{fail_on}'", file=sys.stderr)
    print("ocr: fix them, or bypass this push with: git push --no-verify", file=sys.stderr)
    sys.exit(1)

if threshold is not None:
    print(f"\nocr: push allowed — nothing at or above '{fail_on}'", file=sys.stderr)
else:
    print("\nocr: push allowed — review is advisory (OCR_FAIL_ON=none)", file=sys.stderr)
PY

exit "$gate"
