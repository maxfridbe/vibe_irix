#!/usr/bin/env bash
source "$(dirname "$0")/common.sh"
[[ "$(uname -s)" == Darwin ]] || { echo 'macOS builds require a Mac with Xcode command-line tools.' >&2; exit 1; }
profile=release
flags=(--release)
if [[ "${1:-}" == --debug ]]; then profile=debug; flags=();
elif [[ -n "${1:-}" ]]; then echo "Usage: $0 [--debug]" >&2; exit 2; fi
cargo build --locked "${flags[@]}" --bin vibe_irix
out="$IRIX_PACKAGES/macos/$IRIX_VERSION/$profile"
mkdir -p "$out"
cp "$CARGO_TARGET_DIR/$profile/vibe_irix" "$out/"
cp version.txt LICENSE docs/PLATFORMS.md "$out/"
python3 Tooling/package_notices.py "$out"
tar -czf "$out/../vibe-irix-$IRIX_VERSION-macos-$(uname -m)-$profile.tar.gz" -C "$out" .
echo "macOS package: $out (unsigned)"
