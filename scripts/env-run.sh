#!/usr/bin/env bash
# Validate and run commands with Varlock-resolved environment variables.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

if [ "${1:-}" = "load" ] || [ $# -eq 0 ]; then
  exec npx varlock load
fi

exec npx varlock run -- "$@"
