#!/usr/bin/env bash
source "$(dirname "$0")/common.sh"
profile=release
flags=(--release)
if [[ "${1:-}" == --debug ]]; then profile=debug; flags=();
elif [[ -n "${1:-}" ]]; then echo "Usage: $0 [--debug]" >&2; exit 2; fi
cargo build --locked "${flags[@]}" --bin vibe_irix
out="$IRIX_PACKAGES/linux/$IRIX_VERSION/$profile"
mkdir -p "$out"
cp "$CARGO_TARGET_DIR/$profile/vibe_irix" "$out/"
cp version.txt LICENSE docs/PLATFORMS.md "$out/"
python3 Tooling/package_notices.py "$out"
cp docs/config/vibeirix.yml "$out/vibeirix.yml.example"
tar -czf "$out/../vibe-irix-$IRIX_VERSION-linux-$(uname -m)-$profile.tar.gz" -C "$out" .
echo "Linux package: $out"
