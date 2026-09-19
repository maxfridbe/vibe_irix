# Historical README — before the September 2026 repository cleanup

This is an archive of the previous project notes. Build commands and paths may be obsolete; use [the current README](../../README.md) and [build guide](../BUILDING.md).

# Vibe IRIX

<img src="assets/branding/logo.svg" width="96" alt="Vibe IRIX logo">

A working Rust recreation of the **IRIX 6.5 Indigo Magic / 4Dwm desktop**, built from `../GameBase`. Original vector icons, warm ivory-gray active 4Dwm chrome with L-shaped corner grips based on the supplied Blender-on-IRIX reference, Motif-style controls, movable/resizable windows, four desks, and a shared virtual filesystem. It recreates the desktop shell; it does not emulate the IRIX kernel or run MIPS/UNIX applications.

![Vibe IRIX desktop](docs/screenshots/desktop.png)

## Run locally

```bash
cargo run --locked
```

Linux needs a C linker, the X11 development libraries, and a working Vulkan or OpenGL driver. Inside a development container, forward an X display for an interactive launch. `./run_linux.sh debug` is also available. All development/build commands run locally; no Podman wrapper is required.

## Use the desktop

- Click an icon to select it; double-click or use its context menu to open it. Drag desktop icons to reposition them.
- **Desktop → Customize Desktop** opens icon zoom (28–128 px), interface scaling (30–200%), background and grid settings. Drag or scroll the icon thumbwheel; use the scale slider for the whole interface. Directory View and Icon Catalog each have their own independent icon-size thumbwheel. `Ctrl++` (or `Ctrl+=`), `Ctrl+-`, and `Ctrl+0` increase, decrease, and reset the whole interface. Shifted plus and numpad plus/minus work too, including while editing. The host display DPI multiplies this logical UI scale.
- Enable **Horizontal Toolchest** in Desktop Settings for the compact menu strip. It falls back to vertical when there is insufficient width; the preference is saved with the session.
- Drag the bottom-bar percentage horizontally to change desktop scale (30–200%); right enlarges, left shrinks. A normal click does not change the scale.
- **Wheel zoom:** hold Ctrl and scroll up/down anywhere to scale the entire UI. Without Ctrl, scrolling over an icon-size thumbwheel changes only its view; ordinary scrolling elsewhere stays local.
- **Touch and pen:** tap to select, double-tap to open, or hold an icon/title for 600 ms to open its context menu. Move before the hold completes to drag. Enable **Touch / pen controls** in Desktop Settings for 44 px controls, a larger resize grip, and hold support for pens delivered as mouse input. Additional contacts cancel the current pointer action.
- Windows recover their prior size and position after zooming back out or enlarging the viewport. Moving/resizing a constrained window deliberately keeps your new layout. This geometry also survives Save/Load Session.
- Drag title bars; resize from any edge or corner. Double-click a title to maximize/restore. The small square minimizes, the large square maximizes, and the upper-left menu closes or moves the window to another desk.
- Restore minimized windows by double-clicking their desktop icons. `Alt+Tab` cycles windows; `Alt+F4` closes the active window.
- The four desk buttons switch workspaces. **Desk Overview** previews windows and offers Tile/Cascade.
- Drag documents onto Jot in Icon Catalog to open them, or folders onto Directory View. Incompatible drops leave the virtual data unchanged and report an error.
- **Directory View** navigates folders and opens documents in **Jot**. Save or `Ctrl+S` writes to the virtual filesystem. Modified documents get a Save/Discard/Cancel close prompt.
- **File System Navigator** (Desktop menu, or Catalog → Desktop Tools) displays the virtual filesystem as perspective blocks. Double-click folders/files to open; use Back/Up/Root, name search, camera presets, drag empty ground to orbit, or scroll to zoom. Ctrl-wheel still scales the entire shell. Camera and directory marks are currently transient.
- **Console / winterm** uses a navy terminal surface, light gray monospaced text and a left scrollbar. It supports `help`, `uname`, `hinv`, `whoami`, `pwd`, `ls`, `cd`, `cat`, `mkdir`, `touch`, `echo`, `clear`, and command history. It never runs a host shell. Example: `echo hello > Documents/hello.txt`.
- **Save Session** in Desktop Settings writes `.vibe-irix-session.json` in the launch directory. **Load Session** restores virtual files, buffers, settings, desks and window positions. Persistence is explicit; closing the host app without saving a session loses changes since the last session save.

Icon Catalog has sloped tabs below its icon pane and a visible result count. System Manager, Quick Answers, and a vector clock are also included. Hardware information is simulated; the clock measures session elapsed time.

## Architecture

| Module | Responsibility |
| --- | --- |
| `src/lib.rs` | GameBase's shared Bevy bootstrap; native entrypoint; DPI/input/render scale synchronization |
| `src/chrome.rs` | Shared 4Dwm frame geometry for patterned vector borders, title controls and hit testing |
| `src/input.rs` | Touch cancellation, multiple-contact suppression and pointer-only pen hold support |
| `src/vector.rs` | Concave vector path tessellation |
| `src/icons.rs` | Original perspective icons, outlines, shadows and application magic carpets in 100×100 vector coordinates |
| `src/widgets.rs` | Beveled controls, thumbwheel, palette and bundled typography |
| `src/shell/` | Separate composition, desktop, Toolchest, input and action/confirmation modules |
| `src/model.rs` | Serializable window/desktop state and session validation |
| `src/system.rs` | Virtual filesystem and bounded command interpreter |
| `src/apps/` | Separate modules for each built-in application |
| `src/application.rs` | Public application interface and renderer registry |
| `src/commands.rs` | Typed commands between applications and the host |
| `src/window_manager.rs` | Window traversal, focus/stacking, frame interaction and resize policy |
| `src/scroll.rs` | Shared arrow-ended scrollbar with egui wheel/touch behavior |
| `src/platform.rs` | Session storage boundary; current implementation uses one local JSON file |

**Bevy 0.15 + egui 0.29** provide rendering, input, text and layout calculations. The application paints its own IRIX-style vector geometry rather than using egui's default window chrome. A standalone native Rust Clay layout core calculates title-bar cells; egui handles application layout and input. Bevy's input conversion, UI viewport and GPU transforms all use the same scale factor.

The base's native library, embedded-assets mechanism, Android entrypoint, and platform build scripts are retained. Dependencies for the original 3D game have been removed; Bevy audio supports the Audio Panel host adapter. macOS and Windows runtime validation remain future work; Linux and browser adapters are implemented; an ARM64 Android test APK is also built and signature/package-verified, with physical-device testing pending. Android session saves use app-private storage. Browser files and sessions persist per origin. See [platform builds and mount configuration](docs/PLATFORMS.md).

## Validation and screenshots

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --example capture
```

`capture` renders the actual egui tessellated UI with a small CPU test renderer. It produces desktop, icon-settings and scaled-interface screenshots without requiring a display or GPU. Input tests drive the same shell with real egui mouse, keyboard, touch and pointer-only pen events. Physical touchscreen and stylus hardware validation remains pending.

For a complete native Bevy/X11 smoke test, install `xvfb`, `xdotool`, `python3-pil`, and `python3-xlib`, then:

```bash
cargo build --locked
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
  xvfb-run -a -s '-screen 0 1280x800x24' python3 scripts/native-smoke.py
```

The software Vulkan override is only for Xvfb, which cannot present using the host AMD driver. Adjust the ICD path for your distribution. Native screenshots capture the entire composited X window, including egui; Bevy's camera screenshot alone omits that overlay.

## Requirements and references

[requirements.md](requirements.md) tracks stable `REQ-UI-*`, `REQ-WM-*`, `REQ-APP-*` and `REQ-ARCH-*` IDs, implementation status, discoveries and deferred work. [docs/references](docs/references/README.md) contains attributed IRIX screenshots and links to SGI's original UI guidelines.

Application icons are original geometry. Historical screenshots are reference-only and are not embedded into the application. Liberation fonts are bundled under their included license in `assets/fonts/LICENSE.txt`. The GameBase Apache-2.0 license is retained in `LICENSE`.

## Android test build

```bash
./scripts/build-phone.sh
```

For an optimized, non-debuggable APK, run `./scripts/build-phone.sh --release`. It produces `dist/vibe-irix-<version>-arm64-release.apk`. Both variants currently use the existing Android test signing key, so they can replace each other on a test device.

Requires JDK 21 (`javac`), the local Android SDK, NDK 26.1.10909125, build tools 34.0.0, ARM64 Rust target and cargo-apk. The script builds, strips unused native symbols, compresses and signs `dist/vibe-irix-<version>-arm64-debug.apk` with the existing Android debug key. This test package targets ARM64 Android 8 or newer, uses landscape orientation and enables touch controls by default. The app icon opens the desktop directly. Access the Java recovery screen from Desktop Settings → Android storage / recovery, or hold the Android home-screen app icon → Storage / Recovery. Choose/create **Downloads/vibeirix** and grant access to mount that folder at /mnt/android; existing files are preserved. The built-in virtual tree remains read-only and is not copied into the folder. Save Session writes `.vibe-irix-session.json` there. Without a folder grant, built-in files remain readable and sessions use private storage. APK signing, manifest, ARM64 entrypoints and 16 KiB ELF load alignment are checked; physical device testing remains pending.

## Application extensions

Implement `application::Application` and register it through `shell.applications.register(AppKind::Files, my_app)`. The renderer receives a clipped window body, its window state, shared virtual desktop services and an action queue through `AppContext`. Window chrome, stacking, dragging and resizing stay in `window_manager.rs`. Each built-in app lives in `src/apps/`; shared vector controls and scrollbars stay outside those modules.

The registry currently replaces renderers for typed application slots. Arbitrary dynamic application IDs and external binary plugins are not implemented yet.

Session storage is also replaceable: assign `shell.session_store = SessionBackend::new(my_store)`, where `my_store` implements `SessionStore`. Application extensions can reuse the public `widgets`, `icons` and `scroll` modules. See [architecture and extension boundaries](docs/architecture.md).

## Logo and versions

The user-supplied ribbon logo is preserved as the canonical [SVG](assets/branding/logo.svg), with a [512px PNG](assets/branding/logo.png) export. The SVG retains its gradients, transparent background, knockout strokes and glow. The in-app header uses a cached PNG texture so these SVG effects match the launcher exports; the browser uses the SVG directly. Regenerate assets with `python3 scripts/generate-logo.py` (GdkPixbuf with SVG support).

Public versions use **vYY.MMdd.##**, in UTC, starting each day at `00`. Run `./increment_version.sh` to advance; `./increment_version.sh --check` checks synchronized metadata. `version.txt` is authoritative. Cargo uses `YY.M.D+rev.N` because SemVer forbids padded numeric components and cargo-apk limits each component to 255. The phone packager sets the requested public versionName and a monotonic `YYMMdd##` versionCode before signing, and rejects an APK built with a stale Cargo version. Raw cargo-apk output retains its internal version; use `scripts/build-phone.sh` for distributable test builds.

Version rollover, leap dates, format validation, revision overflow and backward-date protection are tested by `python3 scripts/test_version.py`.

Phone packaging also checks that `resources.arsc` is uncompressed and four-byte aligned, as Android 11+ requires. Regression checks: `python3 scripts/test_apk_checks.py`. The v26.0912.00 logo APKs had a compressed resource table; use v26.0912.01 or newer.


### Native Rust layout module and SVG viewer

`crates/clay-layout` is a standalone, dependency-free Rust port of Clay v0.14's
layout core, exposed by the application as `vibe_irix::clay`. It drives title-bar
cell geometry and is tested against 24 upstream C fixtures. See
[the module README](crates/clay-layout/README.md) for its API, verification commands
and explicit parity limits. No C implementation is linked into the application.

Double-click `/usr/people/guest/Vibe-IRIX.svg` in Directory View to open the SVG
viewer. Wheel over the image to zoom around the pointer, drag to pan, and use
Fit or 1:1 to reset. The left-side ribbed zoom wheel supports dragging, scrolling
and arrow keys; its square reset button returns to 1:1. Ctrl-wheel scales the entire desktop. New virtual systems
include an expanded IRIX directory hierarchy; saved sessions retain their files.
Settings now uses the shared Motif scrollbar. Touch title dragging uses eight
physical pixels of movement before beginning and retains stationary long-press.

## Additional IRIX applications

Launch **Audio Panel** from Toolchest → System or the Control Panels catalog.
Its stereo faders, meters, Monitor and Mute operate on a generated test signal;
turn on Test tone to hear it when a host output device is available. It starts
silent and never resumes a tone from a saved session. Hardware microphone capture
is not implemented. Native audio uses Bevy's output backend, separate from the
portable mixer model; Linux builds require ALSA development libraries.

**IRIS Showcase** and **Chess** are in Toolchest → Desktop and the application
catalog. Showcase draws shapes, text and the app logo on pages with rulers,
selection/movement and undo. Save writes a custom `.showcase` JSON document to
the virtual filesystem; Export SVG opens the current page in the SVG viewer.
It does not read the original SGI binary document format. Chess supports legal
moves, promotion, hints, undo and an optional basic computer opponent; game state
is included in session saves.

In **File System Navigator**, drag the file plane to pan, Shift-drag to orbit
(or enable Orbit drag for touch), use arrow keys while pointing inside the view
to walk, and turn the wheel to zoom. Camera changes and directory arrivals animate.
The scene shows the current directory; recursive directory landscapes remain
future work. `cargo run --example capture-new-apps` captures these applications,
including a populated virtual demo directory for the FSN screenshot.

Showcase's **Master Gizmo** is a separate shell window, with a 64-color grid and
vector icons for selection, text, logo, line, filled/outline shapes, rounded
rectangles, triangles and diamonds. It moves and resizes independently, follows
its document's desk/minimization and closes with the document. Use **Gizmos** to
reopen it. Select an object before applying color, duplicating, raising or lowering.

Chess now uses procedural **3D meshes**, including solid turned bodies, crowns,
crosses, turreted rooks and extruded knights. Shift-drag or right-drag rotates the
camera; **Orbit camera** enables ordinary drag for touch. Wheel zooms the board;
**Reset view** restores the camera. Geometry, lighting/projection and surface
picking are separate from the chess rules and rendered through the shared UI
triangle renderer. `docs/screenshots/chess-orbit.png` shows the rotated board.

## TypeScript editor and scripted windows

In **Jot**, choose **TS example** to open the bundled `Fluent-demo.ts`, then
**Run TS** or **Ctrl+Enter**. TypeScript files receive syntax highlighting;
console output and errors appear below the source. **Stop TS** ends that run.

The embedded Boa runtime creates normal shell windows and handles their control
callbacks and resize hooks. TypeScript describes rows and columns with fixed,
fit, grow or percentage dimensions; the native Rust Clay module lays them out.
See [the TypeScript API guide](docs/typescript.md) for examples, controls,
lifecycle and current runtime/platform limits.


On Android, right-click or touch and hold a file in **Directory View** or
**File System Navigator**, then choose **Send…** to open the Android share chooser.
Folder-backed files share their document URI; private virtual files share a cached
copy through a read-only provider. The receiving app gets temporary read access.

The recovery launcher defaults to OpenGL ES compatibility graphics and hardware
audio off. If the desktop crashes, hold the home-screen app icon → **Storage / Recovery**
and use **Export crash reports (.tar.gz)**. Reports go to `Downloads/vibeirix/crashes`; Android 11+ exit details
and Android 12+ native tombstones are included when the OS provides them. These
are crash reports, not full process core dumps. The reported phone crash has not
been reproduced locally; physical device verification remains pending.

Use **New TS** then **Paste script** in Android Jot to paste a complete generated
script. The [LLM scripting contract](docs/LLM-SCRIPTING.md) documents the fluent
`app.startWindow(...) ... app.endWindow()` API and every supported control.

Desktop Settings → **Show contents while dragging** switches between live window
movement and a wire outline committed on release. The preference survives session
save/load; resizing continues to show contents.


## WebAssembly database demo

Open `/usr/people/guest/demos/Database.ts` in Jot and press **Run TS**. The inventory
app runs real SQLite 3.53.4 compiled to WASM, with parameterized inserts, editable
SQL, totals and paginated results. Each run owns a fresh in-memory database.

The ordinary demo module `require('./sqlite.ts')` wraps SQLite. Scripts load standalone module bytes with
`irix.wasm.load(bytes)`, call exports and copy/grow memory. Wasmi interprets modules
inside the existing script worker with fuel and memory limits; no JIT is needed
on Android. Browser/Emscripten/WASI imports and database disk persistence are
not implemented. See [demo source/build notes](demos/README.md) and the
[LLM API contract](docs/LLM-SCRIPTING.md).


Android releases before **v26.0912.06** can fail before desktop startup with
`UnsatisfiedLinkError: cannot locate symbol __cxa_pure_virtual`. The native audio
dependency linked libc++ without the NDK's separate C++ ABI archive. Android builds
now statically link that archive and enforce defined symbols at link time. The
packager also rejects unresolved C++ runtime symbols; its regression check rejects
the reported .04 APK and accepts .06. This resolves the reported linkage defect;
phone startup beyond that point still requires a device retest.


**Export crash reports (.tar.gz)** also writes
`Downloads/vibeirix/crashes/vibe-irix-crash-logs-<timestamp>.tar.gz`, containing
all visible app-exported text logs and native tombstones in that directory. Send
this one file for diagnosis. Original reports remain; older archives are excluded
from new bundles. `python3 scripts/test_crash_archive.py` checks the Java writer's
text and binary round trip.


Starting with **v26.0912.07**, opening the app goes directly into the desktop.
Use **Desktop Settings → Android storage / recovery** for folder grants,
graphics/audio settings and compressed crash reports. If the desktop cannot
start, hold the Android home-screen app icon and choose **Storage / Recovery**.
Fully close and reopen the app after changing folder or graphics/audio options.


The database demo is a three-file package: **Database.ts**, **sqlite.ts** and **sqlite.wasm**.
The app installs them together in Home/demos; the script explicitly loads
`./sqlite.wasm`. No manual extraction is needed. File creation
now uses extension-appropriate MIME types, fixing the previous `.ts.txt` suffix.
Previously created `.ts.txt` files remain intact; open the actual `.ts` file.
WASM path loading uses the virtual filesystem and supports binary sidecars in
session saves, Android scoped storage and outgoing file sharing.


**Database.ts, sqlite.ts and sqlite.wasm are embedded in the app.** Open **Home → demos →
Database.ts → Run TS**. All three files are available in the read-only virtual filesystem, including for
older saved sessions. Android storage mounts separately at `/mnt/android`. No ZIP extraction or download is required. Existing
files and edits are preserved.


Android filename creation now verifies the returned document name and repairs
provider-appended extensions with rename. Earlier releases also repaired legacy seeded
`Database.ts.txt` / `sqlite.wasm.txt` names when the correct file is absent. If
an old bundled WASM file lacks its binary header, it is preserved as an invalid
backup before restoring the embedded module. Directory View has TS/WASM badges;
legacy `.ts.txt` scripts enable Run TS, while WASM files no longer open as text.
`python3 scripts/test_document_names.py` exercises suffix repair and refusal.


Jot now has visible two-axis Motif scrollbars and touch drag panning even while
text has focus. Its **Demos** button opens **Home → demos**, with Hello, Calculator,
Checklist (Todo.ts) and SQLite examples. Existing files in the older `demo` folder
are preserved. Script startup reports its phase; worker panics/disconnections,
thread creation failures and startup timeouts appear in Jot’s output/status.

Android text fields now have a native IME bridge: tap Jot or a script text field
to open the soft keyboard; tap again to reopen it after dismissing with Back.
The bridge forwards Unicode composition, committed text, deletion, Enter and
cursor keys. Physical-device keyboard verification is pending. Boa uses its
portable `jsvalue-enum` representation on every host to avoid the NaN-boxed value
assertion reported on Android; desktop script tests exercise this same mode.

Desktop Clock and Winterm's `date` now read device local time (including its UTC
offset), independently of animation/session timing. On Android this comes from
`java.time`, so timezone changes use the phone's own timezone database.

Jot accepts stationary touch taps for caret placement and keyboard entry; drag
still pans. Winterm focuses its prompt when activated. Desktop and Directory
View support rectangle selection, Shift/Ctrl additive selection, Ctrl+A, arrows
and Enter. Double-tapping the upper-left chrome button closes a window.

Scripts can build once and update controls by ID; see the new bundled
`demos/Controls-by-id.ts` and [LLM scripting guide](docs/LLM-SCRIPTING.md).
Closing the final script window now ends its worker and reports completion.

Platform mount setup and browser builds: [PLATFORMS.md](docs/PLATFORMS.md), with an [example vibeirix.yml](docs/config/vibeirix.yml).
