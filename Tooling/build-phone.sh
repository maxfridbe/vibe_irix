#!/usr/bin/env bash
# Single-ABI APK (ARM64 by default); build_android.sh builds all four ABIs.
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
arch=armv8
while (( $# )); do
    case "$1" in
        --release) build_flags=(--release); shift ;;
        --arch) arch="${2:?--arch requires a value}"; shift 2 ;;
        *) echo "Usage: $0 [--release] [--arch armv7|armv8|x86|x86_64]" >&2; exit 2 ;;
    esac
done
triple="$(python3 - "$arch" <<'PY'
import sys
sys.path.insert(0, 'Tooling')
from android_targets import ANDROID_TARGETS
if sys.argv[1] not in ANDROID_TARGETS:
    sys.exit('Unknown Android architecture: ' + sys.argv[1])
print(ANDROID_TARGETS[sys.argv[1]][1])
PY
)"
# Limit these overrides to Android releases, including on hosted runners.
if (( ${#build_flags[@]} )); then
    export CARGO_PROFILE_RELEASE_OPT_LEVEL=z
    export CARGO_PROFILE_RELEASE_LTO=thin
    export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8
fi
cargo metadata --locked --no-deps --format-version 1 > /dev/null
lock_before="$(sha256sum Cargo.lock)"
cargo apk build "${build_flags[@]}" --lib --target "$triple"
[[ "$(sha256sum Cargo.lock)" == "$lock_before" ]] || { echo "cargo-apk changed Cargo.lock; review dependency changes before packaging." >&2; exit 1; }
python3 Tooling/package-phone.py --arch "$arch" "${build_flags[@]}"
