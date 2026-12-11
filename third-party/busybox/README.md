# BusyBox WASI guest

The embedded `crates/irix-kernel/assets/busybox.wasm` comes from
https://github.com/MentalGear/busybox-wasm-wasi/tree/e5b43e203f587e05be8a46c36061e9c4f0a3afdb
(`wasm-wasi` branch, `busybox.wasm`). It is a separately licensed GPL-2.0 BusyBox
guest program; `LICENSE` is retained here. `source.tar.gz` is the full corresponding
upstream source snapshot at that exact commit, including build instructions,
configuration, and its prebuilt module. It is intentionally a source input, not
a generated release artifact. No modifications were made to the WASM binary.

To rebuild upstream, unpack `source.tar.gz` and follow `WASI_BUILD.md` and
`Makefile.custom` with the specified WASI toolchain. The app's normal build uses
the checked-in guest and does not download tools or compile C. Vibe IRIX's Rust
WASI host services live separately in `crates/irix-kernel`.

This is the plain WASI build, **without a shell**. It does not provide WASIX
fork/exec, job control, sockets or a PTY. Rust provides Winterm's limited command
parser, text pipelines, redirection, current directory and virtual mounts. The
WASI libc starts at `/`; Rust resolves common file operands against Winterm's
current directory. Unrecognized applets should use absolute virtual paths.
