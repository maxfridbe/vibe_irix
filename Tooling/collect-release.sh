#!/usr/bin/env bash
# Run from the repository root with an unused output directory.
set -euo pipefail
version=$(cat version.txt)
if [[ ! $version =~ ^v[0-9]{2}\.[0-9]{4}\.[0-9]{2}$ || $version != "$1" ]]; then
  echo "Release tag $1 must match version.txt ($version) and vYY.MMDD.##" >&2
  exit 1
fi
mkdir "$3"
for target in linux windows web android-armv7 android-armv8 android-x86 android-x86_64; do
  case "$target" in
    linux) suffix=linux-x86_64-release.tar.gz ;;
    windows) suffix=windows-x86_64-release.zip ;;
    web) suffix=web-wasm-release.tar.gz ;;
    android-*) suffix="${target#android-}-release.apk" ;;
  esac
  file="vibe-irix-$version-$suffix"
  dir="$2/vibe-irix-$target"
  test -s "$dir/$file"
  cp "$dir/$file" "$3/"
  (cd "$3" && sha256sum "$file") | diff - "$dir/SHA256SUMS"
  cat "$dir/SHA256SUMS" >> "$3/SHA256SUMS"
done
(cd "$3" && sha256sum --check SHA256SUMS)
