#!/bin/bash
# Launches Studio on a project, waits for the viewport to settle and prints
# the memory the system charges to the process, by category.
#
#   scripts/measure-memory.sh [project-folder] [seconds]
# Needs an unlocked screen: nothing is drawn while the window is hidden.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PROJECT="${1:-$ROOT/examples/basic-scene}"
WAIT="${2:-8}"
"$ROOT/dist/Hydro Studio.app/Contents/MacOS/HydroStudio" --project "$PROJECT" >/dev/null 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true' EXIT
sleep "$WAIT"
footprint "$PID" | awk '/Dirty +Clean/{p=1} p' | head -16
footprint "$PID" | grep -E "phys_footprint(_peak)?:" || true
