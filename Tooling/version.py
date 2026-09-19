#!/usr/bin/env python3
"""UTC calendar versions: public vYY.MMdd.##; Cargo YY.M.D+rev.N."""
import argparse
from datetime import date, datetime, timezone
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]

def parse(value):
    match = re.fullmatch(r"v(\d{2})\.(\d{2})(\d{2})\.(\d{2})", value)
    if not match:
        raise ValueError(f"Invalid calendar version: {value}")
    year, month, day, revision = map(int, match.groups())
    return date(2000 + year, month, day), revision

def formats(day, revision):
    public = f"v{day:%y.%m%d}.{revision:02d}"
    cargo = f"{day.year % 100}.{day.month}.{day.day}+rev.{revision}"
    code = int(f"{day:%y%m%d}{revision:02d}")
    return public, cargo, code

def bump(current, today):
    try:
        day, revision = parse(current)
    except ValueError:
        if not re.fullmatch(r"\d+\.\d+\.\d+", current):
            raise
        return formats(today, 0)
    if today < day:
        raise ValueError("UTC date precedes current release; refusing to decrease version")
    revision = revision + 1 if today == day else 0
    if revision > 99:
        raise ValueError("Daily revision exhausted (99); wait for the next UTC date")
    return formats(today, revision)

def sync(root, public, cargo, code):
    manifest = root / "Cargo.toml"
    manifest.write_text(re.sub(r'^version = "[^"]+"', f'version = "{cargo}"', manifest.read_text(), count=1, flags=re.M))
    lock = root / "Cargo.lock"
    lock.write_text(re.sub(r'(\[\[package\]\]\nname = "vibe_irix"\nversion = ")[^"]+', lambda m: m[1] + cargo, lock.read_text()))
    gradle = root / "android/gradle/app/build.gradle"
    text = re.sub(r'versionName "[^"]+"', f'versionName "{public}"', gradle.read_text())
    gradle.write_text(re.sub(r"versionCode \d+", f"versionCode {code}", text))
    (root / "version.txt").write_text(public + "\n")

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    current = (ROOT / "version.txt").read_text().strip()
    if args.check:
        import tomllib
        public, cargo, code = formats(*parse(current))
        assert tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"] == cargo
        lock = tomllib.loads((ROOT / "Cargo.lock").read_text())
        assert next(p["version"] for p in lock["package"] if p["name"] == "vibe_irix") == cargo
        gradle = (ROOT / "android/gradle/app/build.gradle").read_text()
        assert f'versionName "{public}"' in gradle and f"versionCode {code}" in gradle
        print(f"{public} • Cargo {cargo} • Android {code}")
    else:
        public, cargo, code = bump(current, datetime.now(timezone.utc).date())
        sync(ROOT, public, cargo, code)
        print(f"{current} → {public} (Cargo {cargo}, Android {code})")
