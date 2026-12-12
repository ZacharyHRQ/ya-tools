#!/usr/bin/env bash
# Starts a throwaway dev Worker for the UI tests: its own D1 state (reset every
# run, so tests start from seeds/dev.sql) on its own port, so it never touches
# the database you use with `wrangler dev`.
set -euo pipefail
cd "$(dirname "$0")/../.."
STATE=tests/ui/.state
PORT="${UI_PORT:-8790}"
rm -rf "$STATE"
export CI=1 WRANGLER_HIDE_BANNER=true
npx wrangler d1 migrations apply brighton-journey-dev --local --env dev --persist-to "$STATE" >/dev/null
npx wrangler d1 execute brighton-journey-dev --local --env dev --persist-to "$STATE" --file seeds/dev.sql >/dev/null
exec npx wrangler dev --local --env dev --persist-to "$STATE" --port "$PORT"
