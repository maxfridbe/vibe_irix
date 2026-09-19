# Vibe IRIX

A living homage to SGI IRIX and the Indigo Magic desktop, built in Rust on the
GameBase foundation. Sharp vector graphics, sculpted controls, expressive windows,
and playful applications bring a remarkable workstation interface to modern hardware.

The project has three aims:

1. **An homage** to a late, great operating-system UI.
2. **A playground** for new interface and design concepts in the spirit of SGI's inventive UX.
3. **A historical reenactment** of the look, feel and everyday interactions of IRIX.

This is an independent recreation, not an IRIX kernel, binary emulator or collection
of the original proprietary applications. Historical fidelity and experimentation
coexist; experimental features are identified below.

![Vibe IRIX with compact status bands and desktop zoom controls](screenshots/native-desktop.png)

## Features

- **Indigo Magic desktop:** Toolchest, multiple desks, window stacking, shading,
  resize handles, outline dragging, vector icons, global zoom, and touch/pen interactions.
  Desktop preferences persist in `.Xdefaults` (`Xdefaults` on Android); slow mode controls 3D camera animation.
- **Directory View and FSN:** browse a read-only virtual IRIX tree and mounted host
  folders, or navigate an animated three-dimensional plane of files.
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

![FSN's animated file landscape](screenshots/fsn-plane.png)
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
./full_build.sh --check       # Show installed/missing toolchains; no builds
./full_build.sh               # Release builds for installed targets
./full_build.sh linux web     # Require these targets
./full_build.sh --all         # Require every supported target
./Tooling/run_linux.sh debug  # Run locally on Linux
```

`Tooling/` contains build and verification scripts. `Artifacts/` contains build
caches, versioned packages and logs. `screenshots/` holds maintained app captures.

See [building](docs/BUILDING.md), [platform mounts](docs/PLATFORMS.md),
[TypeScript API](docs/LLM-SCRIPTING.md), [requirements](requirements.md), and the
[cleanup TODO](docs/TODO.md). Linux and web have runtime smoke checks; Android has
package checks. Physical Android, Windows and macOS validation remains separate.

The application needs no Node/npm runtime. npm is used only to install optional
Playwright browser-testing tools; the web app is Rust/WASM with a small browser API adapter.


The experimental branch adds [glteapot](demos/GLTeapot.ts), a public-API TypeScript
example using the early-OpenGL-style canvas subset and executable-scoped
`.Xdefaults` settings. The original GLTeapot icon is credited to Haiku; geometry
comes from freeglut. Both attributions and upstream licenses are under `vendor/`.
Winterm's experimental [BusyBox WASM bridge](docs/WINTERM.md) runs virtual
filesystem applets and starts with `irixfetch`.

![glteapot using the TypeScript GL API](screenshots/glteapot.png)
