# Vibe IRIX — LLM script generation contract

Use this document as the specification when generating JavaScript applications
for Vibe IRIX. Return **plain JavaScript source only**, without Markdown fences,
HTML or explanation. Use local require only when its module files are supplied. The user will paste it into the Android editor.

## Execution environment

- Embedded Boa JavaScript runtime; synchronous scripts and callbacks.
- The global `app` is a fluent UI builder. It creates real, movable, resizable
  Vibe IRIX windows and native controls laid out by the Rust Clay module.
- JavaScript closure state persists until Stop JS, rerun, editor closure or exit.
- Use `let`, `const`, functions, arrays, objects, JSON, Math and template strings.
- No browser DOM, HTML, CSS, Node, npm, ES import/export, fetch, host files,
  timers, workers or Promise scheduling. Do not generate these APIs.
- `console.log`, `console.warn` and `console.error` appear in the editor output.
- Never use an infinite render/event loop. Call `render()` once, then redraw
  from callbacks when application state changes.

## Fluent API — exact signatures

Every builder/control method returns `app`, so chaining and separate statements
both work. Window IDs are nonempty strings. Rebuilding the same named window
updates it instead of opening another window. Close every opened container.

```js
app.startWindow(id, options)
app.endWindow()
app.endwindow()                 // supported lowercase alias
app.startwindow(id, options)    // supported lowercase alias
app.startRow(options)
app.endRow()
app.startColumn(options)
app.endColumn()
app.label(text, options)
app.button(text, onClick, options)
app.textField(value, onChange, options)
app.checkbox(text, value, onChange, options)
app.slider(text, value, min, max, onChange, options)
app.spacer(options)
app.onResize(callback)
app.onClose(callback)
app.getWindow(id)
app.closeWindow(id)
```

`options` is optional for controls and containers. `startWindow` accepts:

```js
{
  title: "My app",
  width: 560,
  height: 440,
  layout: { padding: 12, gap: 8 },
  onResize: ({width, height}) => {}, // optional alternative to app.onResize
  onClose: () => {}                 // optional alternative to app.onClose
}
```

Initial window dimensions include chrome and are logical pixels. The root is a
column filling the client area. Repeated `startWindow` calls do not reset the
user's resized/moved geometry. `onResize` receives **client-area logical pixels**,
initially and whenever the area changes. It is safe to rebuild with `render()`
inside this callback; unchanged dimensions do not emit another resize event.

`onClose` reports closure through the window's chrome. `app.closeWindow(id)`
closes explicitly without calling that callback. Stop JS does not run callbacks.
When a render function builds multiple windows, maintain a visibility flag for
windows the user closed; otherwise a later render can reopen them.

`app.getWindow(id)` returns the underlying object, or `undefined` if the name is
unknown. Its supported methods are `setTitle(text)`, `setContent(node)` and
`close()`. Its `closed` flag indicates that it was closed. Prefer the fluent API
for layout. Never assign callbacks by name as strings; pass actual functions.

## Control values and callback arguments

| Control | Value | Callback |
| --- | --- | --- |
| `label(text)` | String-coercible text | None |
| `button(text, callback)` | Caption | `callback()` |
| `textField(value, callback)` | String | `callback(newString)` |
| `checkbox(text, value, callback)` | Boolean | `callback(newBoolean)` |
| `slider(text, value, min, max, callback)` | Finite number; max greater than min | `callback(newNumber)` |
| `spacer(options)` | Layout space | None |

Store changed values in variables and call `render()` to publish the new UI.
Treat controls as controlled values; callbacks do not mutate your JS variables
unless your callback does so. Give editable controls stable unique IDs.

## Layout options

Common node options:

```js
{ id: "unique-control", width: "grow", height: "fit", enabled: true }
```

- `width`/`height`: a nonnegative pixel number, `"grow"`, `"fit"`, or a percentage
  string such as `"50%"`. Pixels are logical and follow the desktop's zoom.
- `id`: unique within a window. Preserve it when rerendering or reordering.
  Without an explicit ID, the control's position in the tree is its identity.
- `enabled: false`: disables interaction.
- Row/column options also accept nonnegative `gap` and `padding` numbers.
- Width defaults to `"grow"`. Leaf height defaults to the shell's compact/touch
  control height. Containers fit their children, and the root fills the window.
- A growing spacer pushes later controls to the opposite edge.
- The current API has no scroll container, image, canvas, menu, radio button,
  absolute positioning, color or font options. Do not invent these controls or
  options. Content beyond the client area is clipped. Keep layouts compact and
  use the resize hook to choose a row or column for narrow windows.
- Respect touch controls: avoid fixing interactive heights below 44 pixels.

## Complete working pattern

```js
let count = 0;
let name = "IRIX";
let enabled = true;
let level = 40;
let width = 560;
let dimensions = "Resize a corner";

function render() {
  app.startWindow("main", {title:"My Fluent App", width:560, height:440})
    .onResize(size => {
      width = size.width;
      dimensions = `${Math.round(size.width)} × ${Math.round(size.height)}`;
      render();
    })
    .onClose(() => console.log("Window closed"))
    .label(`Hello ${name}: ${count} clicks`);

  if (width < 420) app.startColumn({gap:8});
  else app.startRow({gap:8});

  app.button("Count +1", () => { count++; render(); }, {id:"count", enabled})
     .button("Reset", () => { count=0; render(); }, {id:"reset"});

  if (width < 420) app.endColumn();
  else app.endRow();

  app.textField(name, value => {name=value; render();}, {id:"name"})
    .checkbox("Enable counter", enabled, value => {enabled=value; render();}, {id:"enabled"})
    .slider("Level", level, 0, 100, value => {level=value; render();}, {id:"level"})
    .label(`Content: ${dimensions}`)
    .spacer({height:"grow"})
    .button("Close", () => app.closeWindow("main"))
  .endwindow();
}
render();
```

To open another window from a callback:

```js
function showAbout() {
  app.startWindow("about", {title:"About", width:340, height:220})
    .label("Built with the fluent Vibe IRIX API")
    .button("Close", () => app.closeWindow("about"))
  .endWindow();
}
```

Do not call `showAbout()` while another window is being constructed; call it
from a callback or after the previous `endWindow()`.

## Android workflow

1. Open **Desktop Settings → Android storage / recovery** (or hold the Android
   home-screen app icon → **Storage / Recovery**). Choose/create
   **Downloads/vibeirix** using the system folder
   picker and grant access. Android does not allow selecting the Downloads root
   itself on newer releases; select the **vibeirix subfolder**.
2. Fully close and reopen the app after selecting the folder. It opens directly
   into the desktop. Open Jot and choose **New JS**.
3. Copy the LLM's plain JavaScript source, return to Jot and choose **Paste script**.
   Paste appends; use a fresh New JS buffer for a complete replacement.
4. Choose a filename ending in `.js`, Save, and press **Run JS**. Ctrl+Enter also
   runs when a hardware keyboard is attached. Stop JS closes the run's windows.
5. To share or edit files externally, virtual `/usr/people/guest/Documents/x.js`
   maps to `Downloads/vibeirix/usr/people/guest/Documents/x.js`. All virtual paths
   map relative to the chosen folder. Without a grant, the app uses private
   virtual files instead; it does not silently write to Downloads.

The recovery screen exports available crash reports to `Downloads/vibeirix/crashes`
on Android 10+. After a crash, hold the home-screen app icon → **Storage / Recovery**
and press **Export crash reports (.tar.gz)**. Send the resulting archive.
On Android 12+, Android can supply native tombstone protobufs (`.pb`) alongside
text metadata. These are diagnostic reports, not full process core dumps.
On Android 8/9, reports use the granted folder instead.

## Limits and persistence

A run permits 16 windows, 512 nodes per window, 24 layout levels, 1 MB source and
2 MB UI snapshots. Loop, recursion and stack limits catch common runaway code.
This is not a hardened security sandbox or a strict process memory/time quota.
Source files and editor buffers persist through session saves; executable
contexts do not resume automatically. Mobile runtime behavior still needs
physical-device validation. Use output errors to correct scripts rather than
assuming browser APIs are available.

## WebAssembly and the example SQLite module

The host provides generic synchronous WASM APIs. SQLite is a user module, not a built-in API. Do not use browser
`WebAssembly`, fetch, sqlite3.js, sql.js, Node imports or OPFS.

```js
const sqlite = require('./sqlite.js'); // Ordinary module beside Database.js
const db = sqlite.open(); // Its adjacent sqlite.wasm; a fresh :memory: DB
console.log(db.version);
db.query('CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT)');
db.query('INSERT INTO notes(title) VALUES (?)', ['Hello IRIX']);
const result = db.query('SELECT id, title FROM notes WHERE id > ?', [0]);
// result = {columns:['id','title'], rows:[[1,'Hello IRIX']], changes:1}
// changes is SQLite's count from the last INSERT/UPDATE/DELETE, even after SELECT.
console.log(JSON.stringify(result.rows));
db.close(); // Also freed when the script run ends.
```

The example module exports `sqlite.open(source=__dirname + '/sqlite.wasm')`.
It accepts a WASM byte array or virtual file path. Its implementation in
`Home/demos/sqlite.js` calls `irix.wasm.load`, allocates UTF-8 strings, invokes
SQLite C exports and converts returned pointers into JavaScript values.
`Database.js`, `sqlite.js` and `sqlite.wasm` are ordinary files installed in
`Home/demos`; all three must travel together. Missing or corrupt files throw.
There is no `irix.sqlite` API and no special `irix.wasm.load('sqlite')` identifier.
Relative WASM paths are based on the entry script's directory; inside modules
use `__dirname + '/file.wasm'` to resolve beside that module. Absolute paths refer
to the virtual filesystem (the granted Android Downloads/vibeirix tree), not
arbitrary host paths.

`query(sql, params=[])` accepts one SQL statement and positional string, finite
number or null parameters. Bind user text with `?`; never concatenate user input
into SQL. Results use arrays in column order. SQL NULL becomes null, BLOB becomes
a byte array, numeric columns become JS Number (64-bit integers outside the safe
integer range lose precision; use CAST(column AS TEXT) when exact values matter).
Text and SQL cannot contain NUL. Queries beyond 1000 rows throw; use LIMIT/OFFSET.
Catch errors in callbacks to show a status instead of ending the script. This
adapter uses an in-memory VFS: no disk persistence, host clock or secure random
source. SQLite date/time 'now' uses the fixed Unix epoch. Data is discarded on
close, Stop JS or rerun. The full app example is `demos/Database.js`.

For other standalone binaries:

```js
// bytes is a JS byte array or Uint8Array containing a complete .wasm binary.
const module = irix.wasm.load(bytes); // Or './module.wasm' beside the script.
const value = module.exports.add(20, 22); // Only if that binary exports add.
module.memory.write(1024, [65, 0]);       // Bounds checked copies
const bytesBack = module.memory.read(1024, 2); // Uint8Array
module.memory.writeString(1024, 'Hello'); // UTF-8 with trailing zero; returns byte count
const text = module.memory.readString(1024); // Reads through the first zero
const oldPages = module.memory.grow(1);  // 64 KiB pages; throws if growth fails
module.close();
```

Memory helpers require an exported
memory named `memory`. They copy data, not shared ArrayBuffer views. Allocate
space with the module's allocator before writing; arbitrary addresses can corrupt
its heap. Exported functions accept signed i32, signed i64 (use JS BigInt), f32
and f64. i64 results become BigInt; zero results become undefined and multiple
results become an array. Floating-point arguments/results must be finite.
Globals, tables and imported functions/memories are not exposed. Modules requiring
imports fail with a list of missing imports; this is not a browser polyfill.

Limits: four live modules per run, 4 MiB per module, 64 MiB linear memory per
module, 1 MiB per memory transfer and 20 million interpreter fuel units per module
per script evaluation or UI callback. Closed instances cannot be called;
a trap may leave module state inconsistent, so discard that instance. Browser
worker/WASM-host support and disk-backed database persistence remain future work.

On Android, right-click or touch and hold a file → **Send…** opens the share
chooser in Directory View and File System Navigator.


## Running and editing demos

Jot’s **Demos** button opens `/usr/people/guest/demos`. Hello.js, Calculator.js,
Todo.js, Database.js and sqlite.wasm are embedded and installed automatically.
Hello.js needs only JavaScript; Database.js also needs its adjacent WASM file.
Jot has persistent horizontal/vertical Motif scrollbars. Touch drags pan text
in both directions, including while the editor has focus; taps place the caret.

Startup progress identifies runtime initialization, script execution, WASM file
loading and compilation. Worker failure, disconnection or a 30-second startup
timeout is reported in Jot instead of leaving Starting indefinitely. Runtime
workers have an 8 MiB stack. Phone-specific startup faults still need the reported
error/stage to diagnose; a timeout does not forcibly terminate a blocked thread.

## Build once and modify through fluent setters

`render()` is an optional user-defined helper, not a runtime requirement.
Build once, then modify the existing controls from event handlers:

```js
app.startWindow('example', {title:'Greeting', width:460, height:300})
  .addTextbox('id3', 'IRIX')
  .addLabel('result', 'Enter a name')
  .addButton('greet', 'Greet', () => {
    app.modifyLabel('result').setText('Hello ' + app.getValue('id3')).endModify()
      .modifyTextBox('id3').setValue('').setEnabled(true).endModify();
  })
  .endWindow();
```

- `addTextbox(id, value='', onChange?, options={})`, alias `addTextBox`;
  `addLabel(id,text,options={})`; `addButton(id,text,onClick,options={})`.
- `modifyTextBox`, `modifyLabel`, `modifyButton`, `modifyCheckbox`, `modifySlider`,
  `modifyRow`, `modifyColumn`, `modifySpacer`, and `modifyControl` take
  `(id, windowId?)`. The typed forms check the target kind; modifyControl accepts
  any control. IDs must match exactly one control; pass a window ID for duplicates.
- All return a modification builder. Call setters, then `endModify()` (alias
  `endmodify()`) to apply the staged changes together and return `app` for chaining.
  A builder cannot be reused after ending. Without endModify, changes are not applied.
- Control setters: `setText`, `setValue`, `setEnabled`, `setWidth`, `setHeight`,
  `setGap`, `setPadding`, `setMin`, `setMax`, `setOnClick`, `setOnChange`.
  Use properties appropriate to the control. Textbox setText aliases setValue.
  Sizes accept the same pixels/fit/grow/percent rules as construction.
- Row/column modifiers also support `setChildren(arrayOfNodes)` for replacing
  just that layout subtree (see Database.js results). IDs/types are immutable.
- `modifyWindow(id)` supports `setTitle`, `setWidth`, `setHeight`, `setContent`,
  `setOnResize`, `setOnClose`, followed by endModify. Width/height are outer-window
  pixels; resize callbacks continue reporting client-area dimensions.
- `getValue(id, windowId?)` reads current values. User edits are retained before
  onChange runs. Programmatic setters do not invoke onChange and apply even while
  the control has keyboard focus.
- The earlier direct patch/string modify signatures are replaced by builders.
  Use `app.modifyTextBox('id').setValue('text').endModify()`.
- Closing the last script window completes the run after its close callback;
  the callback may open another window to keep the run alive.

## Local JavaScript modules

The synchronous CommonJS-style loader supports `require('./helper.js')`,
`module.exports`, `exports`, `__filename` and `__dirname`. Extension `.js` may be
omitted. Nested requires resolve relative to the importing module, not the entry
script. Paths remain in the virtual filesystem; only relative module specifiers
(`./` or `../`) are supported, not URLs, npm names, Node built-ins or ES modules.

```js
// helper.js — a separate file beside the entry script
module.exports = {greet: name => 'Hello ' + name};

// Main.js
const helper = require('./helper.js');
app.startWindow('hello').label(helper.greet('IRIX')).endWindow();
```

Each module has its own function scope. Cached exports are reused for the run,
including partial exports during cycles. Failed loads are removed from cache;
errors identify the module path. Restart the script to load edits to cached
modules. Limits: 64 cached modules, 1 MB per source file, 8 MB total UTF-8 source.
The existing VM loop/recursion/stack limits also apply to module evaluation.

Embedded examples in `Home/demos`:
- `Controls-by-id.js`: fluent control modifications and resize hooks.
- `Wasm-basics.js` → `math.js` → `math.wasm`: numeric exports and UTF-8 memory.
- `Database.js` → `sqlite.js` → `sqlite.wasm`: a larger C-API wrapper with SQL.

Old bundled demos are upgraded only when they exactly match the prior shipped
source. Edited copies are preserved and may need manual API conversion.
