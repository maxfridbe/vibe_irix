#!/usr/bin/env python3
"""Include third-party notices and corresponding BusyBox sources in binary packages."""
from pathlib import Path
import shutil
import sys
ROOT = Path(__file__).resolve().parents[1]

def package(destination):
    destination = Path(destination) / 'third-party'
    destination.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / 'LICENSE', destination / 'Vibe-IRIX-LICENSE')
    for name in ('busybox', 'haiku', 'freeglut'):
        shutil.copytree(ROOT / 'vendor' / name, destination / name, dirs_exist_ok=True)
    egui = destination / 'egui_glow'
    egui.mkdir(parents=True, exist_ok=True)
    for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'PATCHES.md'):
        shutil.copy2(ROOT / 'crates/egui_glow' / name, egui / name)
    shutil.copy2(ROOT / 'docs/WINTERM.md', destination / 'WINTERM.md')
    return destination

if __name__ == '__main__':
    package(sys.argv[1])
