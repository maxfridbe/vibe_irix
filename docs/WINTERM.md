# Winterm BusyBox experiment

Branch: `experiment/winterm-busybox-wasm`. Native commands run on a bounded worker.
The browser uses an event-loop task; interpretation is fuel-bounded but a heavy
applet can still occupy the browser thread until its invocation completes.

Winterm starts with `irixfetch`. Examples:

```sh
pwd
ls /usr/people/guest/demos | head -n 5
cat /usr/people/guest/demos/Hello.ts | grep app
printf 'first\nsecond\n' | wc -l
```

Use `cd /mnt/linux` (or `/mnt/android`, `/mnt/web`) before saving. `>` and `>>`
write through the normal platform mount adapter. The built-in system remains
read-only. Only changed virtual test files merge back from a worker; unrelated
live documents are not replaced by a worker's old filesystem snapshot.

This is real BusyBox WASM, interpreted by wasmi behind Rust WASI services, not a
host shell. It has 64 MiB memory, 20 million fuel units per invocation, 1 MiB text
I/O, 128 open descriptors, and eight-stage pipeline bounds. No host process or
unmonitored socket API is exposed. Unsupported syscalls fail explicitly.

Limitations: no ash/sh, variable expansion, globbing, job control, interactive
TTY apps, input redirection, symlinks, deletion/rename, network commands or binary
writes. Pipelines buffer text rather than stream it; this is not a POSIX shell.
Common file applets resolve relative operands in Rust. Other applets may need
absolute virtual paths, and unsupported applet functionality reports errors.
Closing a terminal discards its pending result; already-issued mount writes are
not rolled back. Applet execution is bounded, but there is no interactive signal
or cancellation interface yet.

BusyBox licensing and exact source: [vendor/busybox](../vendor/busybox/README.md).
