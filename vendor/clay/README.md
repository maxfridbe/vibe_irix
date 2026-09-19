# Upstream reference (not compiled into the application)

- Author: Nic Barker
- Source: https://github.com/nicbarker/clay/tree/v0.14
- Header: https://raw.githubusercontent.com/nicbarker/clay/v0.14/clay.h
- License: zlib/libpng, retained verbatim in LICENSE.md
- clay.h SHA-256: c97241cc423af3fa11267978adce9cbb46274a2ad0709a5d4b2b1092dc27599d

The altered native Rust implementation lives in `../../crates/clay-layout`.
Only the optional C geometry oracle includes this header. The application uses
Rust code and has no C build step or Clay FFI dependency.
