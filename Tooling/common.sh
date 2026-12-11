#!/usr/bin/env bash
# Shared repository paths. Source from a build/launch script.
set -euo pipefail
IRIX_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$IRIX_ROOT"
GAME_NAME=vibe_irix
export CARGO_TARGET_DIR="$IRIX_ROOT/Artifacts/build/cargo"
IRIX_VERSION="$(cat "$IRIX_ROOT/version.txt")"
IRIX_PACKAGES="$IRIX_ROOT/Artifacts/packages"
# Panic locations can embed the developer's full registry path in stripped binaries.
# Cargo splits RUSTFLAGS at whitespace, so only add a single intact argument.
if [[ "$HOME" != *[[:space:]]* ]]; then
    export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }--remap-path-prefix=$HOME=/builder"
fi
export PYTHONPYCACHEPREFIX="$IRIX_ROOT/Artifacts/build/python-cache"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/android-sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/26.1.10909125}"
export PATH="$IRIX_ROOT/Artifacts/tools/bin:$PATH"
mkdir -p "$IRIX_ROOT/Artifacts/logs" "$IRIX_PACKAGES"
