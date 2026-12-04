#!/bin/bash
# Builds D2O Studio: the Rust engine as a static library, then the Swift app,
# then the .app bundle in dist/.
#
#   scripts/build-studio.sh            debug build
#   scripts/build-studio.sh release    optimized build
#   scripts/build-studio.sh test       Swift tests against the debug engine
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MODE="${1:-debug}"

case "$MODE" in
  debug | test) CONFIG=debug; CARGO_FLAGS=() ;;
  release)      CONFIG=release; CARGO_FLAGS=(--release) ;;
  *) echo "usage: $0 [debug|release|test]" >&2; exit 2 ;;
esac

# Same deployment target as the Swift package, so that the C code built by
# cargo (QuickJS, blake3) matches the app.
export MACOSX_DEPLOYMENT_TARGET=14.0

cd "$ROOT"
cargo build --locked -p engine-ffi ${CARGO_FLAGS[@]+"${CARGO_FLAGS[@]}"}
LIB_DIR="$ROOT/target/$CONFIG"
test -f "$LIB_DIR/libengine_ffi.a"

cd "$ROOT/studio/macos"
if [ "$MODE" = test ]; then
  # SwiftPM does not track the static library: force a relink of the tests
  # when it changed, or they would run against an older engine.
  TESTS=".build/debug/D2OStudioPackageTests.xctest"
  if [ -d "$TESTS" ] && [ "$LIB_DIR/libengine_ffi.a" -nt "$TESTS" ]; then
    rm -rf "$TESTS"
  fi
  D2O_REPO_ROOT="$ROOT" swift test -Xlinker "-L$LIB_DIR"
  exit 0
fi

# SwiftPM does not track the static library: force a relink when it changed.
BINARY=".build/$CONFIG/D2OStudio"
if [ -f "$BINARY" ] && [ "$LIB_DIR/libengine_ffi.a" -nt "$BINARY" ]; then
  rm -f "$BINARY"
fi
swift build -c "$CONFIG" -Xlinker "-L$LIB_DIR"

# Public name of the app; D2O stays the internal code name.
APP="$ROOT/dist/Hydro Studio.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS"
# The Swift target keeps its internal name; the shipped executable is public.
cp "$BINARY" "$APP/Contents/MacOS/HydroStudio"
cp Resources/Info.plist "$APP/Contents/Info.plist"
# The game runtime, copied into every exported game. Only the release
# runtime is shipped: a debug one would be several hundred megabytes.
if [ "$CONFIG" = release ]; then
  (cd "$ROOT" && cargo build --locked --release -p player)
fi
if [ -x "$ROOT/target/release/player" ]; then
  mkdir -p "$APP/Contents/Resources/Runtime"
  cp "$ROOT/target/release/player" "$APP/Contents/Resources/Runtime/player"
else
  echo "note: no release runtime built; this Studio cannot export games (run: $0 release)"
fi
# Project templates ship inside the application.
mkdir -p "$APP/Contents/Resources"
# Application icon: every size macOS asks for, from the 1024 px source.
ICONSET="$(mktemp -d)/AppIcon.iconset"
mkdir -p "$ICONSET"
for SIZE in 16 32 128 256 512; do
  sips -z "$SIZE" "$SIZE" Resources/AppIcon.png --out "$ICONSET/icon_${SIZE}x${SIZE}.png" >/dev/null
  sips -z "$((SIZE * 2))" "$((SIZE * 2))" Resources/AppIcon.png --out "$ICONSET/icon_${SIZE}x${SIZE}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$(dirname "$ICONSET")"
cp -R "$ROOT/templates" "$APP/Contents/Resources/Templates"
# Ad-hoc signature so that macOS runs the bundle locally. Not a Developer ID.
codesign --force --sign - "$APP" >/dev/null 2>&1
echo "built $APP ($CONFIG)"
