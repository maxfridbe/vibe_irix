#!/usr/bin/env python3
"""Reproduce the bundled memory-only SQLite WASM; requires clang-19 + WASI libc."""
from pathlib import Path
import hashlib, subprocess, urllib.request, zipfile
root = Path(__file__).resolve().parents[1]
source = root / 'Artifacts/build/cargo/sqlite-source'
source.mkdir(parents=True, exist_ok=True)
archive = source / 'sqlite.zip'
if not archive.exists():
    urllib.request.urlretrieve('https://www.sqlite.org/2026/sqlite-amalgamation-3530400.zip', archive)
assert hashlib.sha3_256(archive.read_bytes()).hexdigest() == '628a44cfe82c66aed1ccbbe85a562d2e33ebe64b3288981ed76285612227934e', 'SQLite source checksum mismatch'
with zipfile.ZipFile(archive) as bundle:
    bundle.extractall(source)
source = source / 'sqlite-amalgamation-3530400'
exports = 'malloc free sqlite3_open sqlite3_close sqlite3_errmsg sqlite3_prepare_v2 sqlite3_step sqlite3_finalize sqlite3_bind_text sqlite3_bind_double sqlite3_bind_null sqlite3_column_count sqlite3_column_name sqlite3_column_type sqlite3_column_text sqlite3_column_double sqlite3_column_bytes sqlite3_column_blob sqlite3_changes sqlite3_libversion'.split()
command = ['clang-19', '--target=wasm32-wasi', '--sysroot=/usr', '-mexec-model=reactor', '-O2', '-DNDEBUG', '-DSQLITE_OS_OTHER=1', '-DSQLITE_THREADSAFE=0', '-DSQLITE_OMIT_LOAD_EXTENSION', '-DSQLITE_OMIT_WAL', '-DSQLITE_TEMP_STORE=3', '-DSQLITE_DEFAULT_MEMSTATUS=0', '-DSQLITE_MAX_LENGTH=8388608', '-DSQLITE_MAX_SQL_LENGTH=1048576', '-I'+str(source), str(source/'sqlite3.c'), str(root/'demos/sqlite/host.c'), '-Wl,--initial-memory=2097152', '-Wl,--max-memory=67108864', '-Wl,-z,stack-size=262144', '-Wl,--strip-all']
command += ['-Wl,--export='+name for name in exports]
command += ['-o', str(root/'assets/wasm/sqlite3.wasm')]
subprocess.run(command, check=True)
print('Built', root/'assets/wasm/sqlite3.wasm')

import shutil
shutil.copyfile(root/'assets/wasm/sqlite3.wasm', root/'demos/sqlite.wasm')
