#!/usr/bin/env bash
# Install this repo's git hooks.
#
#   scripts/install-hooks.sh          # pre-push -> scripts/pre-push-ocr.sh
#   scripts/install-hooks.sh --force  # replace an existing, different pre-push
#
# The hook is a symlink, so edits to scripts/pre-push-ocr.sh take effect
# immediately. Skip the review for one push with `git push --no-verify`.

set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

repo="$(pwd)"
script="$repo/scripts/pre-push-ocr.sh"
hooks_dir="$(git rev-parse --git-path hooks)"
mkdir -p "$hooks_dir"
hooks_dir="$(cd "$hooks_dir" && pwd)"
hook="$hooks_dir/pre-push"

if [ ! -f "$script" ]; then
  echo "error: $script is missing" >&2
  exit 1
fi
chmod +x "$script"

if [ -e "$hook" ] && [ ! -L "$hook" ] && [ "${1:-}" != "--force" ]; then
  echo "error: $hook already exists and is not a symlink." >&2
  echo "       move it aside, or rerun with --force to replace it." >&2
  exit 1
fi

ln -sfn "$script" "$hook"

echo "installed: $hook -> $script"
echo "bypass one push with: git push --no-verify"
