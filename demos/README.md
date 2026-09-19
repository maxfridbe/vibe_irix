# Script demos

Open **Home → demos**, or use Jot’s **Demos** button. All examples are embedded:

- **Hello.js**: minimal JavaScript window and counter, no WASM dependency.
- **Calculator.js**: two-number calculator with validation.
- **Todo.js**: editable checklist with completion and removal.
- **Database.js**, **sqlite.js**, and **sqlite.wasm**: SQLite inventory and SQL queries.

Run **Hello.js** first when checking whether JavaScript starts on a device.


Open `/usr/people/guest/demos/Database.js` in the desktop's Directory View,
then choose **Run JS** in Jot. On Android with a folder grant this file appears
under `Downloads/vibeirix/usr/people/guest/demos/Database.js`.

**Database.js**, **sqlite.js**, and **sqlite.wasm** are embedded in the program and installed
automatically in **Home → demos**. No ZIP extraction is needed. With an Android
folder grant, they also appear under `Downloads/vibeirix/usr/people/guest/demos`.
Existing files and user edits are preserved.

The script uses `require('./sqlite.js')`, then `sqlite.open()`. The wrapper loads
its neighboring `sqlite.wasm` through the generic `irix.wasm` API.
A missing or corrupt sidecar produces an error, not an embedded fallback.

The database app runs SQLite 3.53.4 **inside WebAssembly**, interpreted by Wasmi.
Add inventory items with bound parameters, run SQL (including UPDATE and DELETE),
inspect totals and page through results. Each run has a fresh in-memory database;
closing its window or stopping the script discards the data. The UI displays at
most five columns and ten rows per page; the query API allows 1000 result rows.

`sqlite.js` is an editable local module wrapping `irix.wasm.load(__dirname + '/sqlite.wasm')`
and exported SQLite C functions. Other standalone WASM binaries can be passed as
byte arrays or Uint8Array. See [the exact JS API](../docs/LLM-SCRIPTING.md).
This is not a browser WebAssembly implementation; browser/Emscripten/WASI imports,
OPFS and the official browser sqlite3.js loader are not implemented.

## Rebuilding SQLite

The shipped binary is `assets/wasm/sqlite3.wasm`; ordinary app builds need no C
compiler. To reproduce it, install Debian `clang-19 lld-19 wasi-libc
libclang-rt-19-dev-wasm32`, then run `python3 scripts/build-sqlite-wasm.py`.
The script downloads and verifies the SQLite amalgamation's SHA3-256 before
compiling. `sqlite/host.c` supplies a memory-only VFS. It rejects file opens,
uses a fixed epoch clock and deterministic randomness (not suitable for security
or real timestamps). No WASI imports survive linking. WAL, extension loading
and threading are disabled; temporary tables remain in memory.

SQLite source and binaries are public domain: [SQLite license](https://www.sqlite.org/copyright.html).
Source: [SQLite 3.53.4 amalgamation](https://www.sqlite.org/2026/sqlite-amalgamation-3530400.zip).
Build guidance: [SQLite WASM documentation](https://www.sqlite.org/wasm/doc/tip/building.md).

## Small WASM example and fluent modifications

`Wasm-basics.js` imports `math.js`, which loads `math.wasm`, calls the exported
`add` function and round-trips UTF-8 text through an exported scratch buffer.
It uses exactly the same module/host APIs as the SQLite wrapper. Rebuild with:

```sh
clang-19 --target=wasm32 -O2 -nostdlib -Wl,--no-entry -Wl,--export=add -Wl,--export=buffer -Wl,--export-memory -o demos/math.wasm demos/wasm/math.c
```

`Controls-by-id.js` and Database.js build once, then use
`app.modifyTextBox('id').setValue('new').endModify()` and related builders.
See the LLM guide for all setters and module rules.
