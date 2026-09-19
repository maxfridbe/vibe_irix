# Vibe IRIX requirements

Target: IRIX 6.5 Indigo Magic / 4Dwm. Priority: vector UI → components → windowing/layout → useful example applications. This is a virtual shell recreation, not an IRIX kernel emulator. IDs are stable; new discoveries get new IDs.

Status: **Implemented** = code exists; **Verified** = checks completed; **Planned** = not shipped. Validation evidence will be recorded below.

## Vector UI

| ID | Requirement and acceptance | Status |
| --- | --- | --- |
| REQ-UI-001 | Match the user-selected blue-gray 4Dwm reference: fine patterned frame borders, recessed title glyphs, compact bold italic titles, active/inactive blue-gray title bars. [S4] | Implemented |
| REQ-UI-002 | Draw icons from vector primitives (50 px default); resize continuously from 28–128 logical pixels without scaling raster assets. | Implemented |
| REQ-UI-003 | Independently scale the full interface from 30–200%; text, hit targets and window bounds remain aligned. | Implemented |
| REQ-UI-004 | Icons use outlines, shadows and three-quarter perspective. Applications have horizontal/vertical magic carpets for stopped/running state. [S1] | Implemented |
| REQ-UI-005 | Single-click selection, double-click launch, context-menu Open, and draggable desktop icons with optional grid alignment. | Implemented |
| REQ-UI-006 | Reusable beveled buttons, title controls, thumbwheel, sliders, editable text, tabs, scroll areas and selection states. | Implemented |
| REQ-UI-007 | Directory Views and Icon Catalog use distinct gray-green and cadet-blue panes, respectively. [S1] | Implemented |
| REQ-UI-008 | Desktop settings control icon size, background and grid; provide full-interface scaling as a modern extension. [S2] | Implemented |
| REQ-UI-009 | Support file-to-application drag/drop with typed compatibility feedback: files open in Jot, folders in Directory View, incompatible drops report an error without changing data. [S1] | Implemented |
| REQ-UI-010 | Extend keyboard-only navigation and screen-reader semantics beyond baseline egui input. | Planned |
| REQ-UI-011 | Background, Directory View and Icon Catalog have independent 28–128 px thumbwheels, reset to 50 px and session persistence. [S1, S2] | Implemented |
| REQ-UI-012 | Tessellate concave vector paths correctly; folder notches must remain unfilled in either winding. | Verified |
| REQ-UI-013 | Touch hold for 600 ms opens icon/title context menus; release must not launch. Movement beyond 12 logical pixels initiates dragging instead. | Verified |
| REQ-UI-014 | Optional Touch / pen controls use 44 px buttons/title controls and a 36 px corner resize grip, retaining interface scaling. Persist the preference. | Implemented |
| REQ-UI-015 | Pens delivered as pointer input support hold in Touch / pen mode; native secondary-button input remains supported. | Implemented |
| REQ-UI-016 | Canceled touches/pens and additional touch contacts cancel pointer activation without stuck buttons. Multi-finger gestures are deferred. | Verified |
| REQ-UI-017 | Ctrl+plus (including shifted equals and numpad), Ctrl+minus and Ctrl+0 globally scale/reset the complete interface, including while editing; handle repeated presses within a frame. | Verified |
| REQ-UI-018 | Use logical coordinates for frame painting and hit testing; verify 640×480 through 3840×2160 viewports, 30–200% scale, touch targets and live maximized-window viewport changes. | Verified |
| REQ-UI-019 | Ctrl+mouse wheel scales the whole shell; ordinary wheel/drag on an icon thumbwheel changes only that view. Pixel-based wheel events support fractional changes. Global zoom consumes scrolling so underlying controls remain unchanged, and Settings does not quantize fine wheel zoom. | Verified |
| REQ-UI-020 | Catalog tabs use sloped vector geometry below the icon pane, wrapping at narrow widths; reserve visible space for tabs and item counts. Use solid scrollbars with larger touch handles. | Implemented |
| REQ-UI-021 | Catalog has a vertical ribbed vector icon-size wheel with drag, ordinary scroll, keyboard and 50 px reset; Ctrl-wheel remains global zoom. [S5] | Implemented |
| REQ-UI-022 | Directory and catalog scrollbars have arrow buttons, draggable ribbed thumbs, page clicks and touch-sized controls, backed by egui scrolling/clipping. [S5] | Implemented |
| REQ-UI-024 | Catalog tabs use gray folder faces, rounded sloping corners, an open selected seam and zero added horizontal spacing with the row attached to the pane; preserve wrapped rows and enlarged touch targets. [S5] | Implemented |
| REQ-UI-026 | Files and Catalog share thin pane borders, inset content padding and edge-aligned scroll rails. Catalog zoom controls occupy a separate gray gutter; footer and tab space is measured from control/text sizes. | Implemented |
| REQ-UI-025 | Scroll tracks are recessed with beveled arrows and ribbed thumbs. Arrow/page holds repeat after 350 ms and stop on release; zoom-wheel ribs animate their rotation with cylindrical shading. Motion is an interpretation of the still reference. [S5] | Implemented / repeat verified |
| REQ-UI-023 | Settings can switch Toolchest orientation; horizontal menus open beneath their labels, narrow screens fall back to vertical, and the preference survives session save/load. Shared layout drives painting, hit testing and icon exclusion. | Verified |

## Components and applications

| ID | Requirement and acceptance | Status |
| --- | --- | --- |
| REQ-APP-001 | Toolchest launches desktop, system, help and search/catalog tools. | Implemented |
| REQ-APP-002 | Icon Catalog has Applications, Desktop Tools and Control Panels tabs with filtering and launching. [S1] | Implemented |
| REQ-APP-003 | Directory View navigates virtual folders, creates folders, selects and opens text files. | Implemented |
| REQ-APP-004 | Console supports documented virtual commands and command history; no host command execution. | Implemented |
| REQ-APP-005 | Jot edits virtual files, Save/Ctrl+S updates shared filesystem, dirty close requires Save/Discard/Cancel. | Implemented |
| REQ-APP-006 | System Manager reports explicitly simulated hardware and links to tools. | Implemented |
| REQ-APP-007 | Vector analog clock shows session elapsed time; help documents actual controls and limitations. | Implemented |
| REQ-APP-008 | File operations in Console and Jot are immediately visible in Directory View. | Implemented |
| REQ-APP-009 | Add real system clock and richer file operations (rename, move, trash, undo) through virtual services. | Planned |

| REQ-APP-010 | FSN-style File System Navigator renders virtual directories and file-size blocks in perspective, with selection spotlight and current-directory overview. Launch from Desktop menu or Catalog / Desktop Tools. [S6] | Implemented |
| REQ-APP-011 | Navigator supports select/open, Back/Up/Root, search, Directory View handoff, camera orbit/zoom and presets, plus compact touch layout and hold menu. Existing filesystem contents and session window/path state remain shared. | Verified |
| REQ-APP-012 | Extend FSN with recursive overview navigation, file age/size filtering, persistent camera/bookmarks and fly-to transitions. Virtual filesystem currently lacks age metadata. | Directory arrival transitions implemented; bounded recursive overview, metadata filters, persistent camera/bookmarks and fly-to selection implemented |

| REQ-APP-013 | User-supplied SVG logo is canonical; preserve gradients, glow and transparency in About, SVG/PNG assets, Android launcher densities and web favicon. | Implemented |

| REQ-UI-027 | Follow the Guidebook desktop reference for chrome spacing: 7px frame, 8px client inset and a 2px title/client gap; active frame colors are superseded by REQ-UI-032; preserve 44px touch title controls and compact Catalog toolbar. [S7] | Verified |

| REQ-UI-028 | Allow 30–200% desktop zoom through shortcuts, wheel, Settings and session restore. Drag the bottom percentage horizontally in physical screen coordinates; clicking and resting the pointer must not change scale. | Verified |

## Windowing and layout

| ID | Requirement and acceptance | Status |
| --- | --- | --- |
| REQ-WM-001 | Windows raise/focus on click, drag by title, resize from edges/corners and clip their content. | Implemented |
| REQ-WM-002 | Minimize to desktop icon, restore, maximize/restore geometry, close via window menu and Alt+F4. | Implemented |
| REQ-WM-003 | Four virtual desks isolate windows; switch desks and move a window between desks. | Implemented |
| REQ-WM-004 | Desk Overview includes window previews, tile and cascade actions; Alt+Tab cycles current-desk windows. | Implemented |
| REQ-WM-005 | Viewport or scale changes constrain windows so title bars remain reachable. | Implemented |
| REQ-WM-006 | Investigate automatic text-field focus, interactive placement and icon boxes. [S2] | Planned |
| REQ-WM-008 | Window menu toggles sticky visibility across all desks; minimizing, arranging, cycling and saved sessions use the same desk-membership policy. | Verified |
| REQ-WM-009 | Optional pointer focus activates without raising; stationary pointers, held buttons, touch contacts and open shell menus do not trigger hover activation. Click-to-focus remains the default. | Verified |
| REQ-WM-007 | Preserve preferred window geometry through temporary viewport/zoom constraints and session save/load. Intentional drag, resize, tile or cascade establishes a new layout; maximize retains the normal restore geometry. | Verified |

## Architecture and delivery

| ID | Requirement and acceptance | Status |
| --- | --- | --- |
| REQ-ARCH-001 | Start from ../GameBase; retain Bevy application bootstrap, embedded assets and shared library/native entrypoints. | Implemented |
| REQ-ARCH-002 | Separate virtual filesystem, serializable shell/window state, UI controls/icons, application tools and host persistence. | Implemented |
| REQ-ARCH-003 | Use library-managed layout/input (egui); custom tessellated vector painting handles IRIX appearance. No requirement for Clay specifically. | Implemented |
| REQ-ARCH-004 | Virtual filesystem boundary prevents application tools accessing host files or running host programs. | Implemented |
| REQ-ARCH-005 | Explicit Save/Load Session preserves virtual files, window geometry, desks, buffers and settings; report I/O errors. | Implemented |
| REQ-ARCH-006 | Preserve platform-neutral model and GameBase build foundation for later Android/macOS/Windows/web adapters. Cross-platform release validation is separate future work. | Implemented |
| REQ-ARCH-007 | Store actual reference screenshots locally with source attribution and distinguish references from original UI assets. | Implemented |
| REQ-ARCH-008 | Verify model/filesystem behavior, input interactions, scaling and visual output locally. | Verified |
| REQ-ARCH-009 | Implement browser session storage, mobile lifecycle and platform-specific input refinements; Android app-private session storage is implemented. | Planned |
| REQ-ARCH-010 | Window-manager traversal, frame input, stacking and resizing are separate from application rendering and desktop composition. Each built-in app has a dedicated source module. | Implemented |
| REQ-ARCH-011 | Public Application/AppContext interface and registry allow replacing renderers for application slots; commands flow back to the host. Arbitrary dynamic application IDs remain future work. | Verified |
| REQ-ARCH-012 | Produce a signed ARM64 Android test APK with landscape orientation, touch controls enabled and app-private session storage. Record packaging versus physical-device validation separately. | Implemented |
| REQ-ARCH-013 | Session storage is injected through SessionBackend/SessionStore; save, load and invalid-data failures work without host filesystem access in tests. | Verified |
| REQ-ARCH-014 | Desktop composition, Toolchest, input routing and action/confirmation handling have separate modules and small handlers. Shared widgets, icons and scrollbars are public extension APIs. | Implemented |

| REQ-ARCH-015 | Public versions use vYY.MMdd.## with UTC daily revision rollover. Synchronize Cargo-compatible version, lockfile and Gradle metadata; stamped phone packages verify versionName/versionCode and reject stale input APKs. | Verified |

| REQ-ARCH-016 | Build an optimized non-debuggable ARM64 release APK, preserve the public calendar version and launcher resources, verify signing and 16 KiB ELF alignment, and package for phone testing using the existing test key. | Verified |

| REQ-ARCH-017 | APK resource tables must be stored uncompressed and four-byte aligned. Validate the signed artifact; regression tests reject both compression and misalignment. Earlier v26.0912.00 logo packages failed this rule and are superseded. | Verified |

## Sources

- S1: [SGI Indigo Magic UI Guidelines, Chapter 2: Icons](https://techpubs.jurassic.nl/library/manuals/2000/007-2167-003/sgi_html/ch02.html). Documents icon perspective, magic carpets, sizing, pane colors, file typing and catalog categories.
- S2: [SGI Desktop User Guide, Chapter 11: Customizing the Desktop](https://tech-pubs.net/SGI_EndUser/books/Desktop_UG/sgi_html/ch11.html). Documents customization controls including icon sizing and window schemes.
- S5: [Additional IRIX controls screenshot](https://software.majix.org/irix/screenshots/screen.9.big.jpg). Local copy: `docs/references/majix-controls.jpg`.
- S4: [User-selected IRIX screenshot](http://techpubs.spinlocksolutions.com/irix/1.png). Locally stored as `docs/references/spinlock-irix-1.png`; chrome styling follows this reference.
- S3: [IRIX Interactive Desktop screenshots](https://toastytech.com/guis/irix2.html). See `docs/references/README.md` for local files.

- S6: [User-selected FSN screenshot](https://live.staticflickr.com/4283/35037135976_0d90f4a3d5_b.jpg). Local copy: `docs/references/filesystem-navigator.jpg`.

- S7: [Guidebook clean IRIX desktop](https://guidebookgallery.org/pics/gui/extra/irix/desktop.png). Local copy: `docs/references/guidebook-desktop.png`.

## Verification

Local Linux validation:

- `cargo test --locked`: 88 passing application tests (32 model/filesystem/session/vector/SVG/audio/drawing/chess/scripting tests; 56 event-driven UI tests). The separate Clay crate has its own tests and 24 upstream C geometry fixtures.
- Calendar versioning: six Python tests pass; `Tooling/version.py --check` verifies synchronized Cargo/lockfile/Gradle metadata.
- `cargo clippy --locked --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- `cargo build --locked --bin vibe_irix`: passes with the local container toolchain.
- Actual native Bevy rendering on Xvfb / Mesa llvmpipe: desktop screenshot, keyboard zoom, scaled Toolchest pointer activation, enlarged controls, pointer-only pen hold, Ctrl-wheel roundtrip, shifted plus, minus/reset and live host resizing checked. See `Tooling/native-smoke.py` and `screenshots/`.
- Android ARM64 debug APK: built locally, repackaged to 16 MiB, v2/v3 signature verified, NativeActivity exports and 16 KiB ELF load alignment checked. Delivered with `notifyf`; physical-device validation pending.
- CPU captures of actual egui meshes verify vector geometry and layout independently of the display server.
- UI tests exercise title dragging, corner resize, maximize/restore, minimize/restore, desk movement, icon and filename double-click, console keyboard input/history, shared file contents, Jot save/dirty close, zoom shortcuts, settings scrolling at large scale, independent icon zoom, typed drag/drop, touch hold/release, touch dragging/resizing, swipe scrolling, title context menus, pointer-only pen hold, and canceled/multiple contacts.

Native DPI/input/render transforms must be synchronized through Bevy's `EguiSettings`; standalone egui zoom alone is insufficient with this version of the renderer. Camera-only Bevy screenshots omit the egui overlay, so native captures use the composited X window.

Visual matching is an initial recreation, not a pixel-perfect clone. Touch/pen behavior is verified with injected input events; physical touchscreen/stylus hardware, full native DPI testing on multiple monitors and mobile accessibility remain future work. An ARM64 Android debug APK is built and signature/package-verified; physical-device testing is pending. No production Android, macOS, Windows or browser release is claimed yet.

## Native layout and viewer follow-up

| ID | Requirement | Status |
| --- | --- | --- |
| REQ-ARCH-018 | Native Rust Clay layout core in a standalone dependency-free module; retain upstream attribution and compare against the pinned C implementation. No C runtime or platform coupling. Title chrome uses the module. | Implemented; 24 C geometry fixtures |
| REQ-ARCH-019 | Complete remaining clay.h parity: floating attachments, render commands, aspect ratios, text tokenization/cache, scroll momentum and debug tooling. | Adapted Rust APIs implemented for attachments, aspect ratio, geometry/clip commands, text cache, momentum and inspection; not full upstream API/graphical debugger parity; see crates/clay-layout/README.md |
| REQ-APP-014 | SVG viewer opens virtual .svg files, rerasterizes on local wheel zoom, supports Fit, 1:1 and pan; Ctrl-wheel continues scaling the shell. Bundle the user's exact logo as /usr/people/guest/Vibe-IRIX.svg. | Implemented |
| REQ-APP-015 | Seed an IRIX-style virtual directory hierarchy based on the SGI administrator guide; keep host filesystem isolated. Aliases are represented as directories, not emulated symlinks. | Implemented for new virtual systems |
| REQ-UI-029 | Settings uses the shared recessed pane and arrow-ended ribbed scrollbar, including enlarged touch controls. | Implemented |
| REQ-INPUT-001 | Touch title dragging begins after eight physical pixels of motion, includes the initial displacement, and repaints immediately; stationary hold still opens context menus. | Implemented; input regression coverage |

Sources: [Clay v0.14](https://github.com/nicbarker/clay/tree/v0.14),
[SGI IRIX directory organization](https://techpubs.jurassic.nl/library/manuals/2000/007-2825-001/sgi_html/ch03.html).

## Control-panel styling

| ID | Requirement | Status |
| --- | --- | --- |
| REQ-UI-030 | Control panels use an actual upright bold font for group labels, right-aligned field labels beside stacked choices, and beveled diamond radio indicators with a complete blue diamond center. Narrow layouts stack labels above choices; touch targets retain their full row height. | Implemented; Settings orientation, background and focus groups |

| REQ-UI-031 | SVG viewer uses a visible vertical zoom thumbwheel with narrow recessed drum, cylindrical rib spacing/shading and animated rotation. Drag, wheel and arrow keys change image magnification logarithmically; square reset returns to 1:1. Ctrl-wheel remains global. Shared widget preserves Catalog icon sizing. | Implemented; drag/scroll/reset/hover/isolation tested |

S8: [User-selected IRIX control-panel reference](https://eduinf.waw.pl/inf/hist/002_gui/images/irix_12.png), stored as `docs/references/irix-control-panel.png`.


## Window-frame refinement

| ID | Requirement | Status |
| --- | --- | --- |
| REQ-UI-032 | Match the Blender-on-IRIX frame reference with warm ivory-gray active title/frame, dark inner edging, light/shadow bevels, fine frame stippling and 31px L-shaped corner seams. Keep application backgrounds neutral. Both arms of all four grips resize diagonally while holding the opposite corner fixed; preserve enlarged touch targets. | Implemented; all eight arms regression-tested |

S9: [User-selected Blender-on-IRIX window chrome](http://www.cb-visualdesign.fr/share/blender_2-48e_sc01.jpg), stored as `docs/references/blender-irix-chrome.jpg`. JPEG colors are approximate; compact active face is sampled around RGB 196/194/172.

## winterm presentation

| ID | Requirement | Status |
| --- | --- | --- |
| REQ-APP-016 | Console launches a window titled winterm, with reference navy (#000070) background, light gray (#e6e6e6) monospaced text, cyan caret, left Motif scrollbar and prompt following output. Preserve virtual commands/history and clear; keep Console desktop launcher and existing session identifiers. | Implemented; keyboard and scrollback regressions |

S10: [User-selected winterm desktop reference](https://sgi.neocities.org/main.png), stored as `docs/references/winterm-desktop.png`.


| ID | Requirement | Status |
| --- | --- | --- |
| REQ-UI-033 | Horizontal thumbwheels in Directory View and Settings share the SVG viewer wheel's recessed drum, cylindrical shading, rib projection/animation and square reset styling. Preserve established icon-size drag, wheel, keyboard and reset behavior. | Implemented through the shared wheel painter |

## Audio, drawing, chess and file-plane navigation

| ID | Requirement | Status |
| --- | --- | --- |
| REQ-APP-017 | Audio Panel provides stereo input/output faders, level meters, monitor, mute and reset. A generated stereo test signal feeds the virtual mixer; a separate host adapter plays it on available audio hardware. Session loading never starts the test tone. | Implemented; mixer and UI tests. Microphone capture remains pending |
| REQ-APP-018 | IRIS Showcase provides a page canvas, rulers, drawing tools, text, logo insertion, colors, selection/movement, undo, page navigation, save and SVG export through the shared virtual filesystem. | Implemented; custom JSON .showcase documents, not original SGI binary files |
| REQ-APP-019 | Chess presents a perspective board with gold/purple vector pieces, legal moves, promotion, undo, board reversal, draw claims, hints and an optional basic computer opponent. Games survive session save/load. | Implemented; move legality, checkmate, castling, persistence and UI tests |
| REQ-UI-034 | FSN presents files as blocks over a circuit-board-style plane. Drag pans, Shift-drag or Orbit drag rotates, arrow keys walk, and wheel changes camera magnification. Camera controls and directory arrivals animate, while pointer presses stabilize double-click targets. | Implemented; pan/settling and directory interaction tests. Recursive multi-directory scenes remain under REQ-APP-012 |
| REQ-ARCH-020 | Keep portable mixer, drawing-document and chess state separate from application UI. Host audio belongs to the platform adapter; applications operate on the virtual filesystem. | Implemented |

Reference images and source attribution are recorded in `docs/references/README.md`.

| ID | Requirement | Status |
| --- | --- | --- |
| REQ-UI-035 | Showcase Master Gizmo is a separate movable, resizable shell window associated with its document. Use a color grid and two columns of vector tool icons with selected state and tooltips; enlarged touch targets remain available. Keep tools above their document, follow its desk/minimization and remove them when the document closes. | Implemented; ownership, independent dragging, session and drawing interaction coverage |
| REQ-APP-020 | Showcase icon tools create text, logo, line, filled/outline rectangles and ellipses, rounded rectangles, triangles and diamonds. Palette provides 64 colors; selected objects support recoloring, duplication and raising/lowering. Gizmos reopens a dismissed tool window. | Implemented; document SVG export supports the additional geometry |
| REQ-APP-021 | Chess uses solid three-dimensional piece geometry and a thick board, perspective camera, lighting and mesh-surface selection. Shift/right drag or Orbit camera mode rotates the view; wheel zoom and Reset view control the camera without changing game state. | Implemented; orbit/surface picking and legal-move UI coverage |
| REQ-ARCH-021 | Separate procedural chess geometry, projection/rendering/picking, UI and game rules. Cache piece meshes; project and shade their triangles into the existing renderer without host-specific graphics dependencies. | Implemented; depth-ordered triangles with separate board and piece layers |

| ID | Requirement | Status |
| --- | --- | --- |
| REQ-APP-022 | Jot edits JavaScript with lexical syntax highlighting, runs the current buffer via Run JS / Ctrl+Enter, stops a run and displays script output/errors. Bundle an editable virtual-disk example. | Implemented; Unicode/token preservation and end-to-end UI coverage |
| REQ-ARCH-022 | Embed a JavaScript engine behind a worker/message boundary, separate from the desktop model and renderer. Keep closure callbacks alive within a run and validate declarations before applying them. Execution limits preserve responsiveness; no host IO bindings. | Implemented with Boa; native Linux verified, browser worker adapter pending |
| REQ-APP-023 | JavaScript creates and closes shell windows, updates titles/content, handles control callbacks and receives initial/client-area resize and chrome-close events. Rerun replaces the previous run; loading sessions does not execute scripts. | Implemented; callback, input, resize, multiple-window and stop tests |
| REQ-UI-036 | JavaScript declares rows/columns, gaps/padding, fixed/fit/grow/percentage dimensions, labels, buttons, text fields, checkboxes and sliders. Native Rust Clay resolves layout; controls use shell scale and touch sizing. | Implemented; scrolling containers implemented in REQ-UI-049 |


| ID | Requirement | Status |
| --- | --- | --- |
| REQ-APP-024 | Fluent app window/container builders expose all scripting controls, callbacks and resize hooks; provide a standalone LLM Markdown contract and bundled example. | Implemented; builder/callback validation, guide delivered |
| REQ-UI-037 | Persist Show contents while dragging; when disabled, move a wire chrome outline and commit position on release. | Implemented; stationary-content and release regression test |
| REQ-ARCH-023 | Original Android root-mapping design. | Superseded by REQ-ARCH-039: only /mnt/android is backed by Android; bundled virtual files stay read-only and are never automatically copied |
| REQ-ARCH-024 | Java recovery launcher precedes native startup, offers graphics/audio startup options and exports Rust/Java reports and available Android process-exit traces into Downloads/vibeirix/crashes. | Packaged; reported startup crash remains unconfirmed without device evidence; not full core dumps |
| REQ-INPUT-002 | Android Jot supports creating a JS buffer and pasting clipboard scripts for execution. | Implemented; device validation pending |
| REQ-APP-025 | Android file context menus in Directory View and FSN offer Send, opening ACTION_SEND with the file URI, MIME type and temporary read permission. Private virtual files use a non-exported read-only share provider. | Compiled and packaged; chooser/receiving-app device validation pending |

| REQ-ARCH-025 | Each JS worker can instantiate standalone WASM bytes, call numeric exports and copy/grow exported memory. Keep interpreter ownership separate, cap memory/instances/transfers and meter execution per evaluation/callback. | Implemented with Wasmi; numeric/i64, memory bounds, lifetime, malformed module and runaway execution tests; imports/browser WebAssembly compatibility are not implemented |
| REQ-APP-026 | Bundle real SQLite WASM plus a database script under demos, with parameterized SQL, inventory entry, query results, pagination and resizing. Document raw WASM and database APIs for generated scripts. | Implemented; create/insert/select/update/delete, Unicode, error recovery and resize checks. Databases are in-memory for one run; persistence is future work |

| REQ-ARCH-026 | Crash exports distinguish the exporting app version from the crashed process version, retain UTC timestamps/update comparison and record startup phase with Android process state. Java exception reports include version, device, PID, thread and phase. | Implemented; Java compile/package verification, device reproduction pending |

| REQ-ARCH-027 | Android native linkage includes the static C++ ABI runtime required by Oboe/libc++; reject undefined symbols at link time and unresolved C++ runtime symbols during APK packaging. | Implemented in v26.0912.06. User Fold/Android 16 report identifies missing __cxa_pure_virtual in .04; new guard rejects .04 and passes .06. Phone retest pending |

| REQ-ARCH-028 | Export crash reports also bundles all app-exported .txt and .pb logs in the crash directory into a single .tar.gz there. Preserve originals, exclude prior archives and stream binary data without text conversion. | Implemented; production Java archive writer round-tripped with text, binary tombstone bytes and empty files |

| REQ-ARCH-029 | Android app icon launches the native desktop directly. Storage/recovery remains accessible from Desktop Settings and a home-screen app-icon shortcut, including when native startup fails. | Implemented; release manifest/shortcut and Java/Rust compilation checks; device verification pending |

| REQ-ARCH-030 | Virtual files support binary WASM bytes, session persistence and Android SAF binary read/seed/share without text conversion. Resolve script WASM paths relative to the editor filename through the virtual filesystem. | Implemented; relocation, missing/corrupt sidecar, binary session and touch preservation tests |
| REQ-APP-027 | Deliver Database.js with an actual adjacent sqlite.wasm, load it explicitly, and preserve script extensions when creating Android documents. Ship the pair as a ZIP. | Implemented; Android MIME types now reflect file extensions rather than always text/plain; physical provider verification pending |

| REQ-APP-028 | Embed Database.js and sqlite.wasm in the app and automatically populate Home/demo on fresh startup and when restoring older sessions. Android seeds both into the granted folder with no manual extraction; preserve existing user files. | Implemented; embedded byte checks, old-session migration and edit preservation tests |

| REQ-APP-029 | Directory View distinguishes JavaScript and WASM with vector badges. Recognize historical .js.txt scripts as JavaScript and prevent .wasm/.wasm.txt opening as text. | Implemented; association and editor UI regressions |
| REQ-ARCH-031 | Verify the document provider's stored filename after creation, repair appended extensions with rename, retry generic MIME only for new empty files, and report failure rather than accepting an incorrect name. Repair legacy seeded .js.txt/.wasm.txt names; preserve malformed bundled WASM as a backup before restoring embedded bytes. | Implemented; simulated suffix-appending/refusing provider tests; physical provider retest pending |

| REQ-UI-038 | Jot uses a finite text viewport with persistent horizontal/vertical Motif rails. Touch drags pan both axes while focused without modifying source; taps still place the caret. | Implemented; focused diagonal touch pan and horizontal rail tests |
| REQ-ARCH-032 | Script workers report startup stages, catch/report panics, detect disconnection, surface thread creation failures in the editor and report startup timeout. Use a sufficient worker stack for the embedded engines. | Implemented; 8 MiB stack, panic/disconnection/timeout tests. Reported Android Starting stall needs device retest and stage/error evidence |
| REQ-APP-030 | Canonical embedded example folder is Home/demos; bundle independent Hello, Calculator and Todo scripts alongside Database.js/sqlite.wasm. Add a Jot Demos button and preserve older demo files. | Implemented; all examples execute and create windows; calculator result verified |

| REQ-ARCH-033 | Use Boa's portable enum JS values on all hosts so Android pointers cannot trigger the NaN-boxing platform assertion. Desktop demo tests exercise the same representation shipped to Android. | Implemented with jsvalue-enum; packaging scans the actual native library and rejects the known NaN-boxing assertion (rejects .11, passes .12); release device retest pending |
| REQ-UI-039 | Focusing an editable field activates Android's soft keyboard; bridge Unicode text/composition, deletion, Enter and cursor keys into egui. A fresh tap reopens a dismissed keyboard; losing text focus hides it. | Implemented via NativeActivity InputConnection bridge; message/editing tests and Android compilation; Samsung keyboard device retest pending |

| REQ-UI-040 | Wallpaper branding displays the running build version, sourced from the embedded release version and scaled with the desktop, so screenshots identify the installed native build. | Implemented beneath Indigo Magic branding |

| REQ-UI-041 | Desktop Settings provides active-window title/frame color presets and a custom color picker. Apply immediately, persist with the session, preserve the beige default for old sessions and restore it with Reset appearance. | Implemented |

| REQ-UI-042 | Embed OSS sans, serif and monospace fonts with regular/bold/italic/bold-italic faces and license notices. Provide a persisted desktop-family selector, use bundled monospace in editors/terminals and share fonts with SVG rendering without relying on host-installed fonts. | Implemented with Liberation 2.1.0 (OFL-1.1); default Sans, Reset appearance restores Sans |

| REQ-ARCH-034 | Complete a JavaScript run when its last window closes, after processing the close callback; retain final logs and show completion rather than Running. | Implemented; lifecycle and real worker/UI close tests |
| REQ-APP-031 | Fluent JS supports addTextbox/addTextBox, addLabel/addButton, modifyTextBox/modifyLabel/modifyButton/modifyControl and getValue by ID. Retain user edits without rebuilding and apply programmatic changes even while a field is focused. Include an embedded example and LLM documentation. | Implemented; Controls-by-id.js, callback/value retention and focused update tests |
| REQ-UI-043 | Stationary taps in Jot focus its editable text and place the caret while drag gestures pan. Winterm focuses its prompt on activation/tap and accepts commands and history arrows. | Implemented; touch IME/text/cursor and terminal command/history tests; Android device retest pending |
| REQ-UI-044 | Double click or double tap the upper-left chrome button closes its window, without confusing intervening menu commands with consecutive taps. | Implemented; touch and menu regressions |
| REQ-UI-045 | Desktop and Directory View support rectangle icon selection, additive selection, Ctrl+A, spatial arrow navigation and Enter to open the focused selection. Route text-edit arrows to the focused editor rather than icon collections. | Implemented through shared selection module; desktop and directory interaction tests |
| REQ-ARCH-035 | Clock and virtual date command read host local wall time rather than session elapsed time. Android uses the device timezone database and observes timezone changes; animation clocks remain monotonic. | Implemented with Android java.time and native/browser chrono adapters; date/UI verification and Android compilation |

| REQ-APP-032 | All control/window modifications use fluent modifyX(id).setX(...).endModify() builders, with endmodify alias. Stage updates until commit, return app for chaining, keep IDs immutable and support layout subtree and live window geometry changes. | Implemented; staged/committed values, typed setters, focused textbox and native window resize tests; supersedes direct patch signatures in REQ-APP-031 |
| REQ-ARCH-036 | Load ordinary local JS modules with synchronous require, module.exports/exports, module scope, module-relative nested resolution, per-run normalized cache, cyclic partial exports and bounded source loading through the VFS. | Implemented; resolution/cache/cycle/error/size tests; no ES module or Node package loader |
| REQ-APP-033 | SQLite is an editable sqlite.js demo module wrapping generic WASM exports, not a privileged runtime API or special WASM source. Ship Database.js/sqlite.js/sqlite.wasm and a smaller numeric/UTF-8 memory example. | Implemented; SQLite wrapper replacement test, SQL demo tests, Wasm-basics.js/math.js/math.wasm; replaces built-in SQLite convenience API |
| REQ-ARCH-037 | Upgrade obsolete embedded demos only when their exact contents match the previous shipped source, including restored Jot buffers; Android seeded document migration is historical and no longer runs; preserve user edits. | Implemented; virtual session/edit preservation tests and Android bridge compilation |
| REQ-APP-034 | All bundled JavaScript examples and guide examples build windows once and update controls through fluent modifications. Resize callbacks update only size-dependent content; dynamic lists replace only their own subtree. Upgrade unchanged prior examples and guides while preserving user edits. | Implemented; example execution, resize, checklist interaction and migration tests |
| REQ-APP-035 | Netscape-style Navigator offers a location field, in-app links, Back/Forward, Reload, Home, Stop, bookmarks and text zoom. Fetch native HTTP/HTTPS pages in a worker, convert HTML to Markdown without executing page scripts, and reflow text at the current viewport width. | Implemented; conversion, history, redirect/link tests and native capture; web build needs a future network proxy adapter |
| REQ-ARCH-038 | Separate Navigator fetching, HTML conversion, Markdown document rendering and navigation state. Bound request duration, redirects, page size and history; validate destination schemes and expose readable loading/error status. Android enables Internet access. | Implemented; 25-second requests, 8 redirects, 2 MiB bodies and 16 history entries |
| REQ-UI-046 | Markdown Navigator follows the compact IRIX Navigator bands, flat menus/bookmarks, shaded vector toolbar icons, lavender location field and recessed status panes. Use the canonical OS SVG for its app icon, toolbar mark and welcome/splash branding at display density. | Implemented; native screenshots and narrow-window navigation verification |
| REQ-APP-036 | Show a browser-specific versioned splash on launch, dismissible by click/tap/navigation and automatically after 1.4 seconds. Keep a branded welcome page and allow Help → About to replay the splash. | Implemented; lifecycle/interaction test; Android app startup unchanged |
| REQ-UI-047 | File right-click and stationary touch/pen hold open a context menu with Send…; select the target, suppress accidental opening on release, and dispatch the same file through Android ACTION_SEND. Show the Send command consistently in Directory View and FSN; other hosts report their missing share adapter. | Implemented; pointer/touch menu-to-command regressions and Android build; receiving-app device verification pending |
| REQ-APP-037 | Markdown Navigator displays inline images from converted HTML/Markdown, retaining alt text and enclosing links. Resolve relative HTTP/HTTPS URLs, decode off the UI thread, fit images to page width/zoom, and show loading/error fallback text. | Implemented; PNG/JPEG/GIF first frame/WebP/SVG and base64 image data; four concurrent loads, bounded body/decode/cache sizes; image conversion/network/fit tests |
| REQ-APP-038 | Preserve HTML data and headerless layout tables as Markdown tables. Render aligned columns with cell wrapping, links/images, headers and horizontal scrolling for wide grids; retain blank positions for row/column spans as a best-effort approximation. | Implemented; conversion/merged-cell/image/alignment tests and table-layout screenshot; complex CSS/nested layouts are approximate |

| REQ-ARCH-039 | Keep built-in IRIX storage virtual and read-only. Route only normalized /mnt/android paths to the granted Android document tree; preserve existing physical files without seeding or mirroring the virtual tree. Session restore cannot enable virtual writes. | Implemented; mount boundary, read-only write rejection and session tests; Android sharing selects mounted URI or virtual byte cache |
| REQ-UI-048 | Directory View exposes the Android mount and marks virtual directories read-only. New Android documents default to mounted storage; built-in documents offer Save As while permitting scratch editing and execution. | Implemented; mount-aware editor paths and directory toolbar |


| REQ-UI-049 | Fluent JS startScroll/endScroll and modifyScroll builders expose nested bounded vertical/two-axis panes with native IRIX rails, touch/wheel input and retained control identity. Labels wrap after Clay width resolution. | Implemented; real UI scroll/edit test and embedded read-only Scroll-layout.js |
| REQ-ARCH-040 | Extend native Rust Clay with out-of-flow attachments, width-driven aspect ratios, bounded token measurement caching, time-based scroll momentum, geometry/clip commands, clipped picking and inspectable layout diagnostics. | Implemented as host-neutral APIs; extension tests plus original upstream geometry oracle; adapted API rather than full clay.h parity |
| REQ-APP-039 | FSN offers recursive connected overview, clickable fly-to map, persistent camera/bookmarks/orbit/filters, refresh and metadata filtering without blocking the UI or inventing virtual timestamps. | Implemented; scan and session tests; 512 entries, six levels, explicit external mount entry |
| REQ-APP-040 | Navigator preserves nested table grids with links/images and alignment, adapts column widths to content, and cancels pending image results and further image loading on Stop/navigation/close. | Implemented; nested Markdown extension bounded to eight levels, cancellation and width tests; blocked reads remain bounded by network timeout |


v26.0912.24 validation: 133 application tests and 11 standalone Clay tests pass,
including the upstream geometry oracle, JS scrolling/edit retention, first-contact
two-axis touch panning, FSN session persistence, nested tables and image cancellation.
Root and standalone Clippy pass with warnings denied. Native screenshots cover
scroll controls, recursive FSN and nested Markdown grids. Android release is built
locally and package/signature checked; physical-device validation remains pending.
Bundled files remain read-only in the virtual tree; there is no automatic Android copy.

| REQ-APP-041 | Retained JS widgets support staged visibility and subtree deletion, sibling insertion, container append/prepend, and moving existing widgets. Fluent insert construction commits via endInsert; preserve hidden/moved state, remove hidden layout/input, reject invalid structural edits, and isolate callbacks and edit caches when IDs are reused. | Implemented; structural rollback/order, hidden subtree/callback, stale ID and real UI layout/focus tests; embedded read-only Dynamic-widgets.js |

| REQ-ARCH-041 | Route application HTTP through a shared virtual network driver with bounded asynchronous transfers, redirect policy checks, cancellation, session online/host policy and payload accounting without headers/bodies/query logging. | Implemented; local HTTP policy, accounting and response limit tests |
| REQ-APP-042 | Provide an IRIX-styled Network Monitor showing vnet0 requests, sources, destinations, HTTP state, bytes, timing, throughput and host controls. | Implemented; Internet/System launchers |
| REQ-APP-043 | Expose async fetch, local/HTTP resources and images, async CommonJS modules and WASM loading; poll Promise completion without blocking input and cancel resources on script stop. | Implemented; async fetch, VFS/image/WASM/module and bounded Promise tests; Network-fetch.js demo |
| REQ-UI-050 | Expose native horizontal thumbwheel, editable file-path bar and menu containers/items to JS with callbacks, typed chained modifiers and retained tree operations. | Implemented; Controls-bars.js and native input/callback tests |

v26.0912.26 validation: 146 application tests pass; final monitor/resource checks
and Clippy with warnings denied pass. Native captures cover file menus, path editing,
thumbwheel input and real localhost request telemetry. Android ARM64 release is built
locally and package/signature checked. Physical-device testing remains pending.

| REQ-ARCH-042 | Embed pinned native Rust Oxc to compile TypeScript scripts and local modules on workers; generated code stays in memory behind the runtime boundary and never appears as virtual files. | Implemented; annotations, generics, enums, namespaces, sync/async modules and source diagnostic tests |
| REQ-UI-051 | Present TypeScript in Jot commands, icons, status, demos, new-file paths and scripting documentation; debounce background syntax checking without executing editor contents or showing stale diagnostics. | Implemented; 350 ms debounce, original-source filename/line/column, typed-controls demo and global API declarations; Oxc syntax checks do not perform assignability/type checking |

v26.0912.27 validation: 151 application tests pass, including native Oxc syntax,
typed execution, enums/namespaces/generics, sync/async module loading, debounced
source diagnostics, bundled TypeScript associations and migration. Root Clippy
passes with warnings denied. Android ARM64 release is built locally with signature,
resource alignment and native symbol checks. Physical-device testing remains pending.

| REQ-ARCH-043 | Bridge validated window commands and acknowledged native state to TypeScript; use dedicated window modifier types, logical geometry, native constraints, same-run ownership and cycle checks. | Implemented; commands, resize synchronization and ownership tests |
| REQ-UI-052 | Expose window position/size constraints, visibility, minimize/maximize/restore, focus/raise/lower/center, desks/sticky state, owned modal tools, move/focus/state callbacks and synchronous close vetoes. | Implemented; native UI/state/close tests and Window-manager.ts |
| REQ-UI-053 | Expose reusable custom controls through a bounded vector canvas display-list API using native rendering, clipping, asynchronous image resources, local pointer capture, touch/pen metadata, wheel/key/focus/context events, retained property modifiers and worker frame scheduling. | Implemented; Canvas-controls.ts and Canvas-animation.ts, retained paint/input/frame tests; documented Canvas-like subset |

v26.0912.28 validation: the 157-test full regression suite passed; additional
native touch-cancellation and reused-ID custom-control tests passed, alongside
nested ownership/focus checks. Final Clippy passes with warnings denied. Native
captures demonstrate window control, an owned modal tool and the vector dial.
Android ARM64 release is built locally and package/signature checked; physical
phone testing remains pending. Canvas limitations are documented in the TS guide.

| REQ-ARCH-044 | Keep the embedded filesystem read-only and export platform storage only beneath `/mnt/<platform>`; configure native directory exports using `~/.config/vibeirix.yml`, respect XDG config/data locations, and support per-export read-only policy. | Implemented; Linux YAML adapter, mount boundary and read-only tests; Android SAF retained |
| REQ-ARCH-045 | Run the shell, Oxc compiler, TypeScript controls, asynchronous resources and WASM interpreter in a browser without native threads; persist browser files and sessions per origin. | Implemented; browser event-loop jobs, portable clocks, Boa browser feature and `/mnt/web` storage; runtime validation below |
| REQ-NET-003 | Route browser HTTP through the same monitored virtual driver, enforce cancellation/time/byte limits, and prevent redirects bypassing policy. | Implemented; streaming fetch, credential omission, redirects rejected; browser CORS restrictions documented |
| REQ-UI-054 | Expose the current platform mount in directory tools, save paths and settings, and preserve shell zoom shortcuts in the browser. | Implemented; platform toolbar and settings, Save As defaults and canvas input handling |

v26.0912.29 validation: 162 Rust tests pass; native and wasm32 Clippy pass with
warnings denied. The Linux interaction smoke check passes using software OpenGL.
Optimized Chromium checks cover startup, keyboard entry, persistent `/mnt/web`
files across reload, TypeScript callbacks, local TS modules, WASM execution,
monitored fetch, asynchronous SVG images and global UI scaling. Session snapshots
reference unchanged bundled binaries rather than copying them into host storage;
standalone VFS and desktop-session round-trips restore those bytes. macOS/Windows
are named by the mount adapter but are not runtime-validated here. Browser CPU
jobs share the event loop; network access is subject to CORS and rejects redirects.


## Repository maintenance and publication

| ID | Requirement and acceptance | Status |
| --- | --- | --- |
| REQ-BUILD-001 | Root `full_build.sh` dispatches platform scripts in `Tooling/`, records per-target logs/results, and returns failure for failed builds or explicitly unavailable targets. Default builds available targets without installing tools or deploying. | Verified |
| REQ-BUILD-002 | Cargo, packaging, local tools and build logs use organized `Artifacts/` directories; existing releases are preserved in its archive. | Implemented |
| REQ-DOC-001 | Brief README explains the three project aims, apps and experimental liberties; maintained captures live in `/screenshots`, with review work tracked in `docs/TODO.md`. | Verified |
| REQ-SEC-001 | Before publication, scan source and accessible Git objects for credential patterns without displaying secret values; missing history must remain an explicit audit limitation. | Implemented |

## Desktop resources and portable source delivery

| ID | Requirement and acceptance | Status |
| --- | --- | --- |
| REQ-UI-060 | Informational application status bands use 115% of the body font line height, independent of touch-control height. | Verified |
| REQ-UI-061 | Narrow minus/plus controls flank the draggable desktop percentage; small screens start at 60–75% unless resources specify a saved scale. | Implemented |
| REQ-ANIM-001 | Slow mode exposes a shared scaled graphics clock (5–100%); FSN camera easing and keyboard flight use it while input and wall-clock timing remain normal. | Implemented |
| REQ-PREF-001 | Desktop appearance and slow-mode preferences automatically round-trip through a human-readable `.Xdefaults` file in writable platform storage. Saved scale overrides device defaults. | Implemented |
| REQ-WEB-001 | First web interaction prompts for a permission-scoped folder; asynchronous file access mounts its vibeirix directory at `/mnt/web`, with explicit browser-only fallback and visible failed-save recovery. | Implemented |
| REQ-BUILD-003 | Commit all build inputs and verify a fresh checkout before creating and sending a Git bundle; exclude generated outputs, private keys and local agent state. | Implemented |
| REQ-UI-062 | Text-entry fields use the sampled blue from the IRIX Navigator reference, brightening on keyboard focus; Jot and TypeScript controls share the component. Winterm retains its terminal palette. | Implemented |

- **REQ-SCRIPT-GL-001**: Provide an importable `irix:gl` early-OpenGL-style canvas subset with immediate primitives, vertex colors, projection/modelview stacks and clip-volume clipping; explicitly document unsupported GL features.
- **REQ-SCRIPT-SETTINGS-001**: Expose live OS settings by key as read-only through `irix:settings`; host-assign each executable a normalized-path namespace for its own JSON values.
- **REQ-STORAGE-SETTINGS-002**: Persist bounded executable resources alongside desktop preferences in `.Xdefaults`; preserve other executable namespaces across desktop saves and report storage failures.
- **REQ-APP-TEAPOT-001**: Launch glteapot from the catalog/toolchest using the public TypeScript GL/canvas/settings modules; include solid/wireframe rendering, rotation controls, Slow mode, and attributed upstream vector icon/geometry.
- **REQ-TERM-WASM-001**: Run BusyBox applets inside a bounded WASI interpreter behind Rust virtual filesystem services, without ambient host shell or socket access.
- **REQ-TERM-WASM-002**: Start Winterm with irixfetch; support limited quoted commands, text pipelines, redirects and per-window working directories, with explicit full-shell limitations.

- **REQ-INPUT-ANDROID-001**: Treat Android IME committed LF/CRLF as Enter, finish composition before keyboard editing, and preserve multiline text entry.
- **REQ-ANIM-002**: Script animation deadlines must progress under continuous pointer input; process bounded input batches before painting once.
- **REQ-PREF-ANDROID-001**: Android settings use visible `Xdefaults` in the granted folder, preserving the X-resources format and importing legacy `.Xdefaults`; create defaults immediately and refresh mount availability after granting access.

- **REQ-INPUT-ANDROID-002**: Request literal, uncorrected keyboard input without personalized learning for code/command/path entry; retain Unicode and multiline editing. OEM keyboard behavior requires device verification.

- **REQ-UI-ANDROID-KEYS-001**: Only Android Winterm exposes a wrapping top key strip with one-shot Ctrl, Esc, Tab, arrows, Home/End and a function-key menu; retain terminal focus and mark unsupported function bindings unavailable.

- **REQ-NAV-CSS-001**: Fetch bounded linked CSS via the monitored asynchronous network driver; resolve first-pass body background/text colors, retaining readable pages when sheets fail.
- **REQ-NAV-LAYOUT-001**: Isolate best-effort CSS layout-to-table conversion in a testable library; preserve source content, links, images and nested grouping without executing scripts.
- **REQ-NAV-STYLE-001**: Default Navigator documents to classic gray, Times-compatible embedded serif and Courier-compatible code fonts; distinguish borderless layout tables from data tables and adapt narrow windows.
