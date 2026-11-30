#!/usr/bin/env bash
# Local PR-Agent review (https://github.com/The-PR-Agent/pr-agent).
#
#   scripts/pr-review.sh            # review HEAD against local `main`
#   scripts/pr-review.sh <base>     # review HEAD against another local branch
#
# Reviews the committed diff between HEAD and the merge base with <base>, and
# writes review.md in the repo root. Uncommitted changes are not reviewed.
#
# Needs an LLM key in the environment (first match wins):
#   ANTHROPIC_KEY   ANTHROPIC__KEY
#   GEMINI_API_KEY  (AI Studio, has a free tier)
#   OPENAI_API_KEY  OPENAI__KEY
# Override the model with PR_AGENT_MODEL. No GitHub token is needed.

set -euo pipefail

cd "$(dirname "$0")/.."

BASE="${1:-main}"
VENV="${PR_AGENT_VENV:-.pr-agent-venv}"

if ! git rev-parse --verify --quiet "$BASE" >/dev/null; then
  echo "error: local branch '$BASE' not found (git branch --list '$BASE')" >&2
  exit 1
fi

if [ -n "$(git status --porcelain)" ]; then
  echo "note: uncommitted changes are ignored — PR-Agent reviews committed HEAD only."
fi

# Provider key -> PR-Agent's env var names, plus a matching model.
if [ -n "${ANTHROPIC_KEY:-}" ] || [ -n "${ANTHROPIC__KEY:-}" ]; then
  export ANTHROPIC__KEY="${ANTHROPIC_KEY:-${ANTHROPIC__KEY:-}}"
  export CONFIG__MODEL="${PR_AGENT_MODEL:-anthropic/claude-sonnet-4-5-20250929}"
  export CONFIG__FALLBACK_MODELS='["anthropic/claude-haiku-4-5-20251001"]'
elif [ -n "${GEMINI_API_KEY:-}" ]; then
  export GOOGLE_AI_STUDIO__GEMINI_API_KEY="$GEMINI_API_KEY"
  export CONFIG__MODEL="${PR_AGENT_MODEL:-gemini/gemini-3.8-flash}"
  export CONFIG__FALLBACK_MODELS='[]'
elif [ -n "${OPENAI_API_KEY:-}" ] || [ -n "${OPENAI__KEY:-}" ]; then
  export OPENAI__KEY="${OPENAI_API_KEY:-${OPENAI__KEY:-}}"
  # Left unset: PR-Agent's own default model applies.
  if [ -n "${PR_AGENT_MODEL:-}" ]; then
    export CONFIG__MODEL="$PR_AGENT_MODEL"
  fi
else
  cat >&2 <<'EOF'
error: no LLM key set. PR-Agent runs on a language model, so one of these is required:
  export ANTHROPIC_KEY=...   # console.anthropic.com
  export GEMINI_API_KEY=...  # aistudio.google.com (free tier)
  export OPENAI_API_KEY=...  # platform.openai.com
EOF
  exit 1
fi

# One-time install into a local venv.
if [ ! -x "$VENV/bin/python" ]; then
  echo "installing pr-agent into $VENV ..."
  python3 -m venv "$VENV"
  "$VENV/bin/pip" install --quiet --upgrade pip
  "$VENV/bin/pip" install --quiet "pr-agent[github]"
fi

# The local provider does not auto-load .pr_agent.toml, so pass it explicitly.
CMD=("${@:2}")
if [ ${#CMD[@]} -eq 0 ]; then
  CMD=(review) # review | describe
fi

CONFIG__GIT_PROVIDER=local \
  "$VENV/bin/python" -m pr_agent.cli \
  --pr_url "$BASE" \
  --extra_config_url .pr_agent.toml \
  "${CMD[@]}"

echo
echo "review written to $(pwd)/review.md"
