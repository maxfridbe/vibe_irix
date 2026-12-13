# Vibe IRIX

**LINUX · WINDOWS · ANDROID · WEB**

*A love letter to the IRIX interface.*

[![Try it live](https://img.shields.io/badge/%E2%96%B6%20%20Try%20it%20live-394F88?style=for-the-badge)](https://maxfridbe.github.io/vibe_irix/)
[![Download latest release](https://img.shields.io/badge/Download-latest%20release-346452?style=for-the-badge)](https://github.com/maxfridbe/vibe_irix/releases/latest)

## File System Navigator

Open **Toolchest → Desktop → File System Navigator** to explore your files
as a three-dimensional landscape. Fly from one directory to the next and
watch the view settle over the folder you selected.

![File System Navigator showing the 3D directory landscape](screenshots/fsn-plane.png)

## Screen Savers

Open **Toolchest → Desktop → Screen Savers…** or use **Desktop Settings**.
Pick a display to preview it, then choose **Start now**. Move the pointer,
tap or press a key to return. **Start after** sets the idle delay and defaults
to **Off**. The saver covers Vibe IRIX only. Your device still controls locking
and power management.

![Screen Savers panel previewing Diatoms](screenshots/screen-savers.png)

[Explore the 15 displays and their IRIX history](docs/SCREEN-SAVERS.md).

## SoundEditor, Audio Panel and Calendar

Open these tools from **Toolchest → System**.

- **SoundEditor** starts with a sample clip. Drag across either waveform to
  select a passage, then play, trim, reverse, normalize or fade it. Double-click
  a WAV in Directory View to edit your own audio. The editor reads mono or
  stereo 16-bit PCM WAVs up to 1,440,000 frames (30 seconds at 48 kHz) and saves
  stereo WAVs. Record uses a test tone unless you select Microphone on desktop.
- **Audio Panel** adjusts left and right levels and shows stereo meters.
  Use Mute to silence playback. On Android, enable hardware audio in the
  launcher for SoundEditor playback.
- **Calendar** opens to the local date. Browse months with the arrows and
  choose Today to return.

![SoundEditor with stereo waveforms alongside Calendar and Audio Panel](screenshots/irix-apps.png)

## The Indigo Magic desktop

Vibe IRIX recreates SGI’s workstation desktop in Rust, from the sculpted
window borders to the Toolchest menus. It runs on Linux, Windows and Android,
or in a WebGL 2 browser using WebAssembly. The first browser visit downloads
the application.

This independent recreation combines familiar IRIX interactions with experiments
in touch input, desktop zoom and scripting. It does not run IRIX binaries.

![Linux desktop with Directory View, Winterm, and Icon Catalog](screenshots/native-desktop.png)

![Android x86_64 emulator running the integrated GLES2 desktop](screenshots/android-x86_64.png)

On Linux and in the browser, click **Kbd** in the Toolchest to open the
on-screen keyboard. On Android, tap the same control.

![On-screen keyboard on the Linux desktop](screenshots/keyboard.png)

See the [WASM desktop](screenshots/web-desktop.png), [original ARMv7 port](screenshots/android-armv7.png) and [capture notes](screenshots/README.md).

## Features

- **Indigo Magic desktop:** Toolchest, multiple desks, window stacking, shading,
  resize handles, outline dragging, vector icons, global zoom, and touch/pen interactions.
  Desktop preferences persist in `.Xdefaults` (`Xdefaults` on Android); slow mode controls 3D camera animation.
- **Directory View:** browse the read-only virtual IRIX tree and mounted host folders.
- **Jot and winterm:** syntax-highlighted editing and a working virtual command console.
- **Markdown Navigator:** fetch pages and render their text, links, tables and images
  as responsive Markdown. A separate [CSS-to-tables module](crates/retro-page/README.md)
  preserves basic layout structure and body colors, with classic gray and embedded
  Times/Courier-compatible defaults. Remote page scripts do not run.
- **IRIS Showcase, Chess and SVG Viewer:** drawing/presentation tools, a 3D chess board,
  and scalable image viewing with workstation-style controls.
- **Desktop utilities:** settings, clock, audio controls, Icon Catalog, and a network
  monitor for application-owned traffic.
- **Embedded demos:** interactive controls, canvas graphics, animation, modules,
  asynchronous resources, and a SQLite WASM example.

![Markdown Navigator with images](screenshots/markdown-navigator-images.png)
![Navigator converting CSS layout into tables](screenshots/navigator-css-tables-wide.png)

## Liberties taken

The interface is resolution-independent and supports whole-desktop zoom, touch,
pen input, and modern platform storage. These are deliberate adaptations.

**TypeScript is our interface laboratory.** An embedded Oxc compiler and scripting
runtime let you create windows, lay out controls, modify widgets by ID, handle
resize/input events, and build custom vector canvas controls. Scripts can import
local modules, fetch resources asynchronously, and call WASM. This is new UX
experimentation—not a claim about the original IRIX scripting environment.

![TypeScript controls, local modules and WASM in the browser](screenshots/web-typescript.png)

## Build and explore

```sh
./full_build.sh --check       # Check the complete matrix; missing tools fail
./full_build.sh               # Linux, Windows, browser/WASM and all four Android ABIs
./full_build.sh android       # All Android ABIs, packaged separately
./full_build.sh android-armv7 android-armv8  # Only the two ARM packages
./full_build.sh linux web     # Only Linux and browser/WASM
./full_build.sh --available   # Explicitly allow missing toolchains to be skipped
./Tooling/run_linux.sh debug  # Run locally on Linux
```

Android APK filenames end in `-armv7-release.apk`, `-armv8-release.apk`,
`-x86-release.apk`, or `-x86_64-release.apk`. These map to `armeabi-v7a`,
`arm64-v8a`, `x86`, and `x86_64` respectively. **ARMv9 devices use the ARM64
(`-armv8`) package**; Android has no separate ARMv9 ABI.
See [Android's supported ABIs](https://developer.android.com/ndk/guides/abis).
The web build is a static WASM website, served over HTTP(S).

Every selected target is attempted, with results in `Artifacts/logs/full-build-*/summary.json`.
A default build succeeds only when the entire matrix succeeds. macOS remains an
optional target built on a Mac with `./full_build.sh macos`.

`Tooling/` contains build and verification scripts. `Artifacts/` contains build
caches, versioned packages and logs. `screenshots/` holds maintained app captures.

See [building](docs/BUILDING.md), [platform mounts](docs/PLATFORMS.md),
[TypeScript API](docs/LLM-SCRIPTING.md), [requirements](requirements.md), and the
[publication guide](docs/PUBLICATION.md). Linux, Chromium and the Android x86_64 emulator rendered the desktop.
Use the native x86_64 APK on x86_64 emulators. In our Android 14 emulator,
running the ARM64 APK through binary translation failed during JNI startup.
Physical ARM devices, 32-bit x86 and Windows still need runtime testing.
The APKs use a development signing key, including optimized builds.

The application needs no Node/npm runtime. npm is used only to install optional
Playwright browser-testing tools; the web app is Rust/WASM with a small browser API adapter.


The desktop includes [glteapot](demos/GLTeapot.ts), a public-API TypeScript
example using the early-OpenGL-style canvas subset and executable-scoped
`.Xdefaults` settings. The original GLTeapot icon is credited to Haiku; geometry
comes from freeglut. Both attributions and upstream licenses are under `vendor/`.
Winterm's experimental [BusyBox WASM bridge](docs/WINTERM.md) runs virtual
filesystem applets and starts with `irixfetch`.

![glteapot using the TypeScript GL API](screenshots/glteapot.png)

## License and downloads

Vibe IRIX project code is available under the [MIT License](LICENSE).
Third-party components and assets retain their own terms, including the
[BusyBox WASM guest and corresponding source](vendor/busybox/README.md),
[fonts](assets/fonts/README.md), Clay, egui_glow, Haiku and freeglut.

Download builds from [GitHub Actions](../../actions/workflows/packages.yml).
See [package verification and development signing](docs/BUILDING.md#github-actions).
