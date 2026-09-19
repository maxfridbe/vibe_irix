#!/usr/bin/env python3
"""Ship the database script and real WASM sidecar without filename rewriting."""
from pathlib import Path
import zipfile

root = Path(__file__).resolve().parents[1]
version = (root/'version.txt').read_text().strip()
files = {name: (root/'demos'/name).read_bytes() for name in ('Database.ts', 'sqlite.ts', 'sqlite.wasm')}
assert files['sqlite.wasm'].startswith(b'\0asm'), 'Sidecar must be a binary WASM module'
assert files['sqlite.wasm'] == (root/'assets/wasm/sqlite3.wasm').read_bytes(), 'Rebuild the SQLite sidecar'
destination = root/'Artifacts'/'packages'/'demos'/version/f'vibe-irix-database-demo-{version}.zip'
destination.parent.mkdir(parents=True, exist_ok=True)
with zipfile.ZipFile(destination, 'w', compression=zipfile.ZIP_DEFLATED) as archive:
    for name, contents in files.items():
        archive.writestr(name, contents)
with zipfile.ZipFile(destination) as archive:
    assert archive.namelist() == list(files)
    for name, contents in files.items():
        assert archive.read(name) == contents
print(destination)
