#!/usr/bin/env bash
source "$(dirname "$0")/common.sh"
profile=release
flags=(--release)
if [[ "${1:-}" == --debug ]]; then profile=debug; flags=();
elif [[ -n "${1:-}" ]]; then echo "Usage: $0 [--debug]" >&2; exit 2; fi
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER:-x86_64-w64-mingw32-gcc}"
cargo build --locked "${flags[@]}" --target x86_64-pc-windows-gnu --bin vibe_irix
out="$IRIX_PACKAGES/windows/$IRIX_VERSION/$profile"
mkdir -p "$out"
cp "$CARGO_TARGET_DIR/x86_64-pc-windows-gnu/$profile/vibe_irix.exe" "$out/"
if [[ "$profile" == release ]]; then
    # MinGW generates COFF symbol names containing absolute build paths.
    x86_64-w64-mingw32-strip --strip-all "$out/vibe_irix.exe"
fi
cp version.txt LICENSE docs/PLATFORMS.md "$out/"
python3 Tooling/package_notices.py "$out"
# Preserve non-system MinGW runtime libraries when the toolchain links them dynamically.
for dll in libgcc_s_seh-1.dll libstdc++-6.dll libwinpthread-1.dll; do
    path="$("$CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER" -print-file-name="$dll")"
    if [[ -f "$path" ]]; then cp "$path" "$out/"; fi
done
python3 - "$out" <<'PY'
import shutil, sys
from pathlib import Path
folder = Path(sys.argv[1])
shutil.make_archive(str(folder.parent / ('vibe-irix-' + folder.parent.name + '-windows-x86_64-' + folder.name)), 'zip', folder)
PY
echo "Windows package: $out (requires testing on Windows)"
