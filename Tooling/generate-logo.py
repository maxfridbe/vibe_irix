#!/usr/bin/env python3
"""Render the user-supplied SVG to platform PNG icons (GdkPixbuf SVG loader)."""
from pathlib import Path
import gi
gi.require_version("GdkPixbuf", "2.0")
from gi.repository import GdkPixbuf

root = Path(__file__).resolve().parents[1]
directory = root / "assets/branding"
def render(path, size):
    path.parent.mkdir(parents=True, exist_ok=True)
    GdkPixbuf.Pixbuf.new_from_file_at_scale(str(directory / "logo.svg"), size, size, True).savev(str(path), "png", [], [])
render(directory / "logo.png", 512)
for density, size in [("mdpi",48),("hdpi",72),("xhdpi",96),("xxhdpi",144),("xxxhdpi",192)]:
    render(root / f"assets/android-res/mipmap-{density}/ic_launcher.png", size)
print("Rendered canonical SVG to 512px PNG and Android launcher densities.")
