#!/usr/bin/env bash
# Export committed branches/tags. Never include ignored outputs or local keys.
source "$(dirname "$0")/common.sh"
git rev-parse --verify HEAD >/dev/null
if [[ -n "$(git status --porcelain)" ]]; then
    echo "Commit source changes before creating a reproducible bundle." >&2
    exit 1
fi
python3 Tooling/audit_publication.py
out="$IRIX_PACKAGES/source/$IRIX_VERSION"
mkdir -p "$out"
git bundle create "$out/vibe-irix-$IRIX_VERSION.bundle" --branches --tags
git bundle verify "$out/vibe-irix-$IRIX_VERSION.bundle"
sha256sum "$out/vibe-irix-$IRIX_VERSION.bundle" > "$out/SHA256SUMS"
echo "Source bundle: $out/vibe-irix-$IRIX_VERSION.bundle"
