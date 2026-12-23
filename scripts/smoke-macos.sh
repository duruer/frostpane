#!/usr/bin/env bash
# macOS smoke: run frostpane --seconds N through the generic runner with snow
# on. It asserts a clean exit and at least one overlay panel; set
# SMOKE_REQUIRE_FRAMES=1 to demand presented frames too (whether a hosted
# runner's display presents them is not verified yet; the count is printed).
# Usage: smoke-macos.sh [-s SECONDS] [-b BINARY]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
[ "$(uname -s)" = "Darwin" ] || { echo "smoke-macos: not macOS" >&2; exit 2; }
export SMOKE_SETTINGS='{"weather":"snow","seenWelcome":true,"matchWeather":false,"randomWeather":false,"matchSeason":false}'
export SMOKE_MIN_PANELS="${SMOKE_MIN_PANELS:-1}"
exec "$here/smoke-run.sh" "$@"
