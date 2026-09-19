#!/usr/bin/env bash
# Local ARM64 APK (pass --release for an optimized build), using GameBase's cargo-apk / NativeActivity path.
set -euo pipefail
source "$(dirname "$0")/common.sh"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/android-sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/26.1.10909125}"
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-C link-arg=-Wl,-z,max-page-size=16384"
# Keep private signing paths out of the source manifest. Checked packages currently
# use the standard development key, including optimized development builds.
export CARGO_APK_RELEASE_KEYSTORE="$HOME/.android/debug.keystore"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
build_flags=()
case "${1:-}" in
    "") ;;
    --release) build_flags+=(--release) ;;
    *) echo "Usage: $0 [--release]" >&2; exit 2 ;;
esac
cargo metadata --locked --format-version 1 > /dev/null
lock_before="$(sha256sum Cargo.lock)"
cargo apk build "${build_flags[@]}" --lib --target aarch64-linux-android
[[ "$(sha256sum Cargo.lock)" == "$lock_before" ]] || { echo "cargo-apk changed Cargo.lock; review dependency changes before packaging." >&2; exit 1; }
python3 Tooling/package-phone.py "${build_flags[@]}"
