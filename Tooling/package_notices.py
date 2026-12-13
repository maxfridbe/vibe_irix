#!/usr/bin/env python3
"""Include third-party notices and corresponding BusyBox sources in binary packages."""
import gzip
import hashlib
import lzma
from pathlib import Path
import shutil
import sys
ROOT = Path(__file__).resolve().parents[1]

def compress_android_sources(busybox):
    """Recompress the copied source tar stream without changing any tar entries."""
    source = busybox / 'source.tar.gz'
    target = busybox / 'source.tar.xz'
    checksums = busybox / 'SHA256SUMS'
    original = source.read_bytes()
    old_line = f'{hashlib.sha256(original).hexdigest()}  vendor/busybox/{source.name}'
    lines = checksums.read_text().splitlines()
    if old_line not in lines:
        raise ValueError('BusyBox source does not match vendor checksum')
    compressed = lzma.compress(gzip.decompress(original), format=lzma.FORMAT_XZ)
    target.write_bytes(compressed)
    lines[lines.index(old_line)] = f'{hashlib.sha256(compressed).hexdigest()}  {target.name}'
    checksums.write_text('\n'.join(lines) + '\n')
    readme = busybox / 'README.md'
    readme.write_text(readme.read_text().replace(source.name, target.name))
    source.unlink()


def package(destination, *, android=False):
    destination = Path(destination) / 'third-party'
    destination.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / 'LICENSE', destination / 'Vibe-IRIX-LICENSE')
    for name in ('busybox', 'haiku', 'freeglut'):
        shutil.copytree(ROOT / 'vendor' / name, destination / name, dirs_exist_ok=True)
    if android:
        compress_android_sources(destination / 'busybox')
    egui = destination / 'egui_glow'
    egui.mkdir(parents=True, exist_ok=True)
    for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'PATCHES.md'):
        shutil.copy2(ROOT / 'crates/egui_glow' / name, egui / name)
    shutil.copy2(ROOT / 'docs/WINTERM.md', destination / 'WINTERM.md')
    return destination

if __name__ == '__main__':
    package(sys.argv[1])
