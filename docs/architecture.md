# Architecture and extension boundaries

The desktop runs on a virtual system. Application code exchanges typed commands with the shell and paints inside a clipped window body. The host supplies input, rendering and persistent storage.

```mermaid
flowchart TD
    Host[Bevy host] --> Input[Contact input adapter]
    Input --> Shell[Shell composition]
    Shell --> Desktop[Desktop and Toolchest]
    Shell --> WM[Window manager]
    WM --> Registry[Application registry]
    Registry --> Apps[Application implementations]
    Apps --> Commands[Typed command queue]
    Commands --> Shell
    Shell --> Storage[Injected SessionStore]
    Apps --> Virtual[Virtual filesystem and desktop state]
```

- `shell/mod.rs` composes a frame; `desktop.rs`, `toolchest.rs`, `input.rs` and `actions.rs` own their separate concerns.
- `window_manager.rs` owns window traversal, stacking, frame interaction and resizing. `chrome.rs` shares geometry between frame painting and hit targets.
- `application.rs` exposes `Application`, `AppContext` and `ApplicationRegistry`. Built-ins are separate modules under `apps/`.
- `widgets.rs`, `icons.rs` and `scroll.rs` expose reusable vector controls. egui supplies clipping, text layout and contact/scroll behavior.
- `platform.rs` exposes `SessionStore` and `SessionBackend`. Its default implementation selects desktop launch-directory storage or Android app-private storage. Hosts can inject another backend.
- `model.rs` holds serializable state and validates sessions. Preferred geometry survives temporary viewport/zoom constraints. Explicit placement changes commit a new layout.

## Application registration

Implement `Application::show(ui, window, context)` and register it with `shell.applications.register(kind, renderer)`. Use `context.actions` for host commands. The registry currently targets the typed `AppKind` slots; arbitrary dynamic application IDs and binary plugin loading remain future work.

## Storage injection

Implement `SessionStore::save` and `SessionStore::load`, then set `shell.session_store = SessionBackend::new(store)`. The backend must be `Send + Sync` because the host stores the shell in a Bevy resource. A load error or invalid snapshot leaves the current desktop intact. The test suite covers a complete in-memory save/load cycle and invalid data.

## Layout changes

Toolchest uses one layout calculation for both orientations, popup anchors and desktop exclusions. When a horizontal strip will not fit, it displays vertically without changing the saved preference. Explicit orientation/control-size changes move overlapping normal windows below the strip. Zoom-only changes retain the existing preferred-geometry behavior.

Keep platform calls out of applications, controls out of host adapters, and application rendering out of the window manager. Extract substantial UI sections into named handlers instead of nesting conditionals and layout closures deeply.

Window membership is centralized in `ShellWindow::on_desk`: sticky windows belong to every desk, including their minimized icons. Unpinning assigns the current desk; explicit movement to the next desk clears sticky state. Both sticky state and the optional pointer-focus preference deserialize with backward-compatible defaults.

The window manager applies hover activation before drawing, without changing stacking order. It requires pointer movement with no held button or touch contact and respects the topmost egui layer and shell menus. Changing the active window releases an old text-field focus; automatically choosing a text field in the newly active application remains future work.

Scroll-button repeat timing is owned by each egui control ID (350 ms initial delay, 55 ms repeat, bounded catch-up). Wheel rotation and tab press animation affect painting only; values, hit targets and drag mapping remain immediate. The catalog measures wrapped tabs using the same font and spacing as their renderer.

Files and Catalog use the shared `scroll::vertical_pane` with a named content background. Six logical pixels of padding belong to the scrollable content, rather than surrounding the rail. Outer frames share one-pixel margin and stroke constants; the rail separator is one pixel. Compact arrows are square, while touch arrows retain their 44-pixel height. Pane height reserves measured footer/tab space instead of application-specific padding allowances.

FSN is registered as `AppKind::Navigator`. Its controller in `src/apps/navigator/mod.rs` reads only the virtual FileSystem interface and dispatches existing OpenFile/OpenDir actions. The separate `scene.rs` projects and depth-sorts vector blocks and handles picking; it performs no filesystem access. File height uses actual file byte length; directory blocks have a distinct color. No age metadata is fabricated. Recursive overview scans up to 512 entries and six directory levels on a worker, and draws parent-child traces and a clickable map. It does not cross into /mnt/android unless that mount is explicitly opened.

Navigator window/path/search/selection/history use serializable ShellWindow fields. Camera targets, orbit mode, filters and directory marks serialize in ShellWindow.fsn. Animation and scan-worker state remain temporary. Metadata reports actual byte size, including binary sidecars; Android reports provider modification times and virtual file ages remain unknown. Narrow windows collapse view/search controls so the scene stays available. Per-block double-click timing prevents rapid menu launches from consuming the first activation.

Desktop scale bounds are shared model constants (30–200%). The bottom-bar scrubber stores its starting scale and physical pointer X position; it updates only on fresh pointer events, preventing a changed UI scale from turning a stationary cached logical coordinate into motion.


JS scroll containers retain child identity and render a nested Clay tree inside
the shared Motif pane adapter. Wrapped label heights are measured after width
resolution. Neither scrolling nor resize callbacks require rebuilding windows.

Navigator uses a bounded inline comment extension carrying base64 Markdown for
nested HTML tables, preserving nested grids, links and images without interpreting
HTML or CSS at render time. Nesting is limited to eight tables. Column widths
consider text length and image content. Row/column spans still reserve empty
positions rather than creating truly merged cells. Image cancellation tokens
invalidate queued results, stop future loads and check each body-read boundary
and before decoding. An already-blocked socket operation ends on completion or
its 20-second overall timeout; cancellation is cooperative.
