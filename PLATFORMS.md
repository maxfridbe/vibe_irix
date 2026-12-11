# Platform storage and local builds

The built-in IRIX tree, scripts, fonts, documentation and demos remain embedded,
virtual and read-only. Nothing copies those files to host storage automatically.
Use Save As to create an editable copy on a platform mount.

## Linux

Run `./Tooling/run_linux.sh debug` for a local development build. The binary is
`Artifacts/build/cargo/debug/vibe_irix`. A release build uses `./Tooling/run_linux.sh`.
A graphical X11 display and OpenGL driver are required. The launcher defaults to
OpenGL for forwarded/container displays; set `WGPU_BACKEND=vulkan` to override.

On first use the application creates `~/.config/vibeirix.yml` and a writable
`~/.local/share/vibeirix/files` directory. It respects `XDG_CONFIG_HOME` and
`XDG_DATA_HOME` when set. The configuration lists exported directories:

```yaml
mounts:
  - name: files
    path: ~/.local/share/vibeirix/files
    read_only: false
  - name: documents
    path: ~/Documents
    read_only: true
```

Those entries appear at `/mnt/linux/files` and `/mnt/linux/documents`.
Names must be unique and contain letters, digits, hyphens or underscores.
Paths must be absolute or begin with `~/`; environment variables are not expanded.
Directories must exist. Omitted `read_only` defaults to true. Restart after editing.
An empty `mounts: []` exports nothing. Invalid configuration reports a filesystem
error instead of silently falling back to different directories. Canonical path
checks reject symlinks outside the export. Do not treat exports as a sandbox
against another host process that can concurrently replace directory symlinks.

Desktop Settings → Open platform storage and the directory toolbar open the mount.
New documents choose the first writable export. Built-in file Save As does likewise.

## Web

`./Tooling/build_web.sh` builds a self-contained static site in `Artifacts/packages/web/<version>/wasm-release` and a
compressed archive beside it. For a faster development build use
`WEB_PROFILE=dev ./Tooling/build_web.sh`. Serve over HTTP, for example:

```sh
version=$(cat version.txt)
python3 -m http.server --directory "Artifacts/packages/web/$version/wasm-release" 8080
```

Open `http://localhost:8080`. WebGL2 and WebAssembly are required. No external
JavaScript CDN, thread pool, cross-origin isolation headers, or server-side
IRIX process is required. The Oxc compiler, TypeScript runtime, WASM interpreter,
vector UI and built-in files run in the browser. CPU jobs use the browser event
loop; large compilation or WASM work can pause rendering while executing.

On the first click/touch (or key press), the web frontend asks to connect a folder.
Choose a parent folder and it uses/creates `vibeirix` inside it, or choose an existing
`vibeirix` directory. This maps to `/mnt/web`; built-ins are never copied there.
Reads and writes use the browser File System Access API asynchronously, with a
hydrated cache for the virtual filesystem. Failed writes remain queued, show a
Retry banner, and warn before closing the tab. Reconnect to refresh externally
changed files. The adapter currently limits connected folders to 64 MiB, 4096
entries and 12 nested levels; select a dedicated application folder.

Folder picking requires a supported browser and a secure context (HTTPS or
localhost). If unsupported, declined or cancelled, explicitly choose browser-only
storage instead. That fallback uses localStorage per origin, persists across
reload, and is removed by clearing site data. Saved directory handles are restored
only while browser permission remains granted; reconnect through Desktop Settings.
See the [browser API documentation](https://developer.chrome.com/docs/capabilities/web-apis/file-system-access).


Fetch, Navigator pages and image requests pass through vnet0. Browser CORS and
mixed-content restrictions still apply. Redirects are rejected because browser
fetch cannot expose every redirect destination before following it. Credentials
are omitted. Use direct CORS-enabled URLs or a separately operated same-origin
backend for pages that deny browser access. Responses are streamed with byte limits,
cancellation and a 25-second timeout. No remote page JavaScript is executed.
Ctrl +/−/0 and Ctrl-wheel scale the IRIX UI while the canvas has focus.

## Other platforms

Android keeps its selected Storage Access Framework folder at `/mnt/android`.
The native adapter uses `/mnt/macos/<name>` and `/mnt/windows/<name>` for future
host builds. Those two platforms have not been runtime-validated in this container.

## Verification

`cargo test --locked` covers the shell and provider boundaries.
`WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a python3 Tooling/native-smoke.py`
checks native input/rendering without a physical display.
`WEB_URL=http://127.0.0.1:8080 CHROMIUM=/path/to/chrome node Tooling/web-smoke.cjs`
checks the served browser build using `playwright-core` and `tesseract`; it uses
a temporary browser profile and does not touch your normal browser data.

## Desktop resources and animation

Desktop preferences save automatically after a brief idle period in `.Xdefaults`
in the writable Vibe IRIX directory: `/mnt/android` (the selected Android folder),
`/mnt/web`, or the first writable native mount (by default `/mnt/linux/files`).
This uses X-resource-style entries, for example:

```text
! Vibe IRIX desktop resources
VibeIrix*uiScale: 0.6
VibeIrix*slowMode: true
VibeIrix*animationSpeed: 0.15
VibeIrix*desktopFont: "Sans"
```

The saved scale overrides first-run defaults: 60% below a 480-point short side,
75% below 650 points, otherwise 100%. Orientation does not change this choice.
The lower desktop strip has minus/plus steps alongside the draggable percentage.
Font, colors, icon size, focus policy, toolchest orientation, touch targets and drag
contents are saved too. Sessions are saved separately as `.vibe-irix-session.json`
in the same mapped directory; new documents and Showcase exports default there.
These are recreation-specific resources, not binary-compatible SGI settings.

Slow mode provides a 5–100% graphics clock shared through `animation::clock(ctx)`.
FSN camera easing and keyboard fly-through movement use its scaled delta.
Input handling, the system clock, network timeouts and script execution stay at
normal speed. The 3D chess board currently moves pieces discretely; there is no
time-based piece animation to slow.

Liberation Sans/Serif/Mono and all their style variants are embedded and licensed
under the SIL OFL. They approximate period Helvetica/Times/Courier roles; they
are not original proprietary SGI fonts. UI text and SVG rendering use these assets.

Script-specific resources now share `.Xdefaults` with desktop preferences, under
`VibeIrixApp*<hex-encoded virtual executable path>*<key>` entries. Values are JSON
literals inside the X-resource-style format. `irix:settings` cannot modify the OS
namespace. This is a Vibe IRIX resource reader, not an implementation of xrdb's
complete wildcard matching/preprocessor semantics. The historical filename and
syntax follow the [X11 resource convention](https://www.x.org/wiki/X11R1/).
