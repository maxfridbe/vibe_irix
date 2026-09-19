# Vibe IRIX — LLM script generation contract

Use this document as the specification when generating TypeScript applications
for Vibe IRIX. Return **plain TypeScript source only**, without Markdown fences,
HTML or explanation. Use local require only when its module files are supplied. The user will paste it into the Android editor.

## Execution environment

- Native Oxc TypeScript compiler with an internal Boa execution engine. Generated code is kept in memory, never shown or saved.
- The global `app` is a fluent UI builder. It creates real, movable, resizable
  Vibe IRIX windows and native controls laid out by the Rust Clay module.
- TypeScript closure state persists until Stop TS, rerun, editor closure or exit.
- Use `let`, `const`, functions, arrays, objects, JSON, Math and template strings.
- No browser DOM, HTML, CSS, Node, npm, runtime ES import/export or host files,
  timers or user workers. Async fetch/resources and Promise callbacks are supported.
- `console.log`, `console.warn` and `console.error` appear in the editor output.
- Never use an infinite render/event loop. Build each window once, then modify
  from callbacks when application state changes.

## Fluent API — exact signatures

Every builder/control method returns `app`, so chaining and separate statements
both work. Window IDs are nonempty strings. Rebuilding the same named window
updates it instead of opening another window. Close every opened container.

```ts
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

```ts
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
initially and whenever the area changes. Clay automatically recalculates layout.
In the callback, use fluent modifiers for size-dependent content such as labels
or pagination. Do not reconstruct the whole window.

`onClose` reports closure through the window's chrome. `app.closeWindow(id)`
closes explicitly without calling that callback. Stop TS does not run callbacks.
Create additional windows only from explicit actions. Updating one window's
controls should never reopen another window the user closed.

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

User edits are retained automatically and available through app.getValue(id).
Use modifyX(id).setX(value).endModify() for affected controls in callbacks.
Keep application state in variables when needed and give controls stable IDs.

## Layout options

Common node options:

```ts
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

```ts
// Build once. Clay handles layout; callbacks modify only the affected controls.
let count=0,nextWindow=1;
function updateGreeting() {
  app.modifyLabel('greeting').setText(`Hello ${app.getValue('name')}: ${count} clicks`).endModify();
}
app.startWindow('main',{title:'Fluent TypeScript',width:560,height:440})
  .onResize(({width,height})=> {
    app.modifyLabel('size').setText(`Client size: ${Math.round(width)} × ${Math.round(height)}`).endModify();
  })
  .onClose(()=>console.log('Main window closed'))
  .addLabel('greeting','Hello IRIX: 0 clicks')
  .startRow({gap:8})
    .addButton('count','Count +1',()=>{count++;updateGreeting();})
    .button('Another window',()=> {
      const id=`extra-${nextWindow++}`;
      app.startWindow(id,{title:'Extra',width:340,height:220})
        .label('Created from a TypeScript callback')
        .button('Close',()=>app.closeWindow(id))
      .endWindow();
    })
  .endRow()
  .addTextbox('name','IRIX',()=>updateGreeting())
  .checkbox('Enable counter',true,value=> {
    app.modifyButton('count').setEnabled(value).endModify();
  },{id:'enabled'})
  .slider('Level',40,0,100,value=> {
    app.modifyLabel('level-value').setText(`Level: ${Math.round(value)}`).endModify();
  },{id:'level'})
  .addLabel('size','Client size: Resize a corner')
  .addLabel('level-value','Level: 40')
  .spacer({height:'grow'})
  .button('Close',()=>app.closeWindow('main'))
.endWindow();
```

To open another window from a callback:

```ts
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
   into the desktop. Open Jot and choose **New TS**.
3. Copy the LLM's plain TypeScript source, return to Jot and choose **Paste script**.
   Paste appends; use a fresh New TS buffer for a complete replacement.
4. Choose a filename ending in `.ts`, Save, and press **Run TS**. Ctrl+Enter also
   runs when a hardware keyboard is attached. Stop TS closes the run's windows.
5. Android storage mounts at **/mnt/android**: `/mnt/android/x.ts` maps to
   `Downloads/vibeirix/x.ts`. Built-in IRIX directories remain virtual and read-only;
   they are never copied into the Android folder. New TS defaults to the mount
   when available. For a built-in document, use **Save As…**, choose its mounted
   destination in File, then Save. Without a grant, buffers can be edited and run
   but cannot be saved to the read-only virtual tree.
6. Existing Android files stay in place. Older files stored under
   `Downloads/vibeirix/usr/people/guest` are now at
   `/mnt/android/usr/people/guest`. Bundled demos run from virtual Home/demos.
   To edit a multi-file project on Android, copy its TypeScript modules and WASM sidecars
   together into a directory under the mount.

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
`WebAssembly`, fetch, sqlite3.ts, sql.ts, Node imports or OPFS.

```ts
const sqlite = require('./sqlite.ts'); // Ordinary module beside Database.ts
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
`Home/demos/sqlite.ts` calls `irix.wasm.load`, allocates UTF-8 strings, invokes
SQLite C exports and converts returned pointers into TypeScript values.
`Database.ts`, `sqlite.ts` and `sqlite.wasm` are ordinary files installed in
`Home/demos`; all three must travel together. Missing or corrupt files throw.
There is no `irix.sqlite` API and no special `irix.wasm.load('sqlite')` identifier.
Relative WASM paths are based on the entry script's directory; inside modules
use `__dirname + '/file.wasm'` to resolve beside that module. Absolute paths refer
to the virtual filesystem, with the granted Android folder mounted only at
`/mnt/android`; arbitrary host paths are inaccessible.

`query(sql, params=[])` accepts one SQL statement and positional string, finite
number or null parameters. Bind user text with `?`; never concatenate user input
into SQL. Results use arrays in column order. SQL NULL becomes null, BLOB becomes
a byte array, numeric columns become TypeScript Number (64-bit integers outside the safe
integer range lose precision; use CAST(column AS TEXT) when exact values matter).
Text and SQL cannot contain NUL. Queries beyond 1000 rows throw; use LIMIT/OFFSET.
Catch errors in callbacks to show a status instead of ending the script. This
adapter uses an in-memory VFS: no disk persistence, host clock or secure random
source. SQLite date/time 'now' uses the fixed Unix epoch. Data is discarded on
close, Stop TS or rerun. The full app example is `demos/Database.ts`.

For other standalone binaries:

```ts
// bytes is a TypeScript byte array or Uint8Array containing a complete .wasm binary.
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
its heap. Exported functions accept signed i32, signed i64 (use TypeScript BigInt), f32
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

Jot’s **Demos** button opens `/usr/people/guest/demos`. Hello.ts, Calculator.ts,
Todo.ts, Database.ts and sqlite.wasm are embedded and installed automatically.
Hello.ts needs only TypeScript; Database.ts also needs its adjacent WASM file.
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

```ts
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
  just that layout subtree (see Database.ts results). IDs/types are immutable.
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

## Local TypeScript modules

The synchronous CommonJS-style loader supports `require('./helper.ts')`,
`module.exports`, `exports`, `__filename` and `__dirname`. Extension `.ts` may be
omitted. Nested requires resolve relative to the importing module, not the entry
script. Paths remain in the virtual filesystem; only relative module specifiers
(`./` or `../`) are supported, not URLs, npm names, Node built-ins or ES modules.

```ts
// helper.ts — a separate file beside the entry script
module.exports = {greet: name => 'Hello ' + name};

// Main.ts
const helper = require('./helper.ts');
app.startWindow('hello').label(helper.greet('IRIX')).endWindow();
```

Each module has its own function scope. Cached exports are reused for the run,
including partial exports during cycles. Failed loads are removed from cache;
errors identify the module path. Restart the script to load edits to cached
modules. Limits: 64 cached modules, 1 MB per source file, 8 MB total UTF-8 source.
The existing VM loop/recursion/stack limits also apply to module evaluation.

Embedded examples in `Home/demos`:
- `Controls-by-id.ts`: fluent control modifications and resize hooks.
- `Wasm-basics.ts` → `math.ts` → `math.wasm`: numeric exports and UTF-8 memory.
- `Database.ts` → `sqlite.ts` → `sqlite.wasm`: a larger C-API wrapper with SQL.

Old bundled demos are upgraded only when they exactly match the prior shipped
source. Edited copies are preserved and may need manual API conversion.

### Scroll containers and responsive labels

Build scroll panes once, then modify their controls by ID. Their native scroll
position and focused text survive callbacks. The pane participates in Clay layout;
its children scroll inside a fixed or growing viewport rather than growing the window.

```ts
app.startWindow('list', {title:'A scrollable list', width:520, height:400})
  .label('Resize this window. This label wraps automatically.')
  .startScroll({id:'items', height:'grow', padding:8, gap:8});
for (let i=0; i<40; i++) {
  app.addTextbox('item-'+i, 'Value '+i, undefined, {height:44});
}
app.endScroll().endWindow();

app.modifyScroll('items').setHeight(240).setPadding(6).endModify();
app.modifyTextBox('item-12').setText('Updated without rebuilding').endModify();
```

Use `horizontal:true` on startScroll for both axes; give wide child rows an
explicit width, e.g. 900, to provide horizontal content. Containers can nest.
The same pane supports wheel, touch pan, draggable scrollbar thumbs and arrow
buttons. `modifyScroll` supports `setChildren`, `setHorizontal`, sizing, gap,
padding and enabled setters. `aspectRatio` (width divided by height) derives an
unfixed height from the resolved width; explicit fixed heights take precedence.
The embedded **Scroll-layout.ts** demonstrates the API. It stays read-only in
virtual Home/demos, along with all other bundled files. Android storage at
/mnt/android receives no automatic copies.

### Hide, show, delete and insert retained widgets

All typed `modifyX` builders support `.hide()`, `.show()`, `.setVisible(bool)`
and `.delete()`, committed by `.endModify()`. Hidden containers hide their
whole subtree, consume no layout space, and receive no input callbacks. Values
and IDs remain available to modifications and getValue, and return when shown.
Delete removes the entire subtree. These operations do not close its window.

```ts
app.modifyTextBox('name').hide().endModify();
app.modifyTextBox('name').show().setText('Visible again').endModify();
app.modifyRow('obsolete-row').delete().endModify();
```

Convenience calls commit immediately and return app:
`app.hide(id)`, `app.show(id)`, `app.deleteWidget(id)` (aliases: delete/remove),
`app.moveBefore(id, anchorId)`, and `app.moveAfter(id, anchorId)`.

Insert using the same fluent widget construction calls, outside startWindow:
```ts
app.insertAfter('heading')
  .addTextbox('new-name', 'Ada', value => console.log(value))
  .addButton('new-save', 'Save', () => console.log(app.getValue('new-name')))
.endInsert();

app.prependTo('items')
  .startRow({id:'first-row', height:44})
    .addLabel('first-label', 'First item')
  .endRow()
.endInsert();
```

`insertBefore` / `insertAfter` add siblings; `appendTo` / `prependTo` add
children to rows, columns or scroll containers, including empty containers.
Finish all nested rows/columns/scrolls before endInsert. Nothing is inserted until
endInsert; cancelInsert discards construction. Use endInsert, not endWindow.

You can also pass one declaration object or an array, keeping callback functions:
```ts
app.insertBefore('heading', {type:'label', id:'intro', text:'Introduction'});
app.modifyColumn('items')
  .append({type:'button', id:'extra', text:'Extra', onClick:()=>console.log('extra')})
.endModify();
app.modifyButton('extra').moveBefore('first-row').endModify();
```

Typed modifiers offer insertBefore/insertAfter(declarations), append/prepend(declarations),
and moveBefore/moveAfter(anchorId). Structural changes are staged until endModify;
use one structural operation per modification. Append/prepend require a container.
Moving preserves widget identity, values and callbacks. Explicit IDs must be unique
within their window. Duplicate IDs, cycles, shared-node insertions, moves into a
widget's own subtree, and deleting/inserting beside the window root are rejected.
A modifier retained after its widget is deleted or replaced cannot edit a new widget
that reuses the ID. Deleted/recreated widgets also receive fresh callback and edit-cache identity.

For IDs shared across windows, pass the window name as the last argument:
`app.hide('name', 'profile')`,
`app.insertAfter('heading', undefined, 'profile').addLabel('new', 'New').endInsert()`,
or `app.modifyTextBox('name', 'profile').show().endModify()`.
The read-only **Home/demos/Dynamic-widgets.ts** is a working example.

### Native bars and thumbwheels

`scrollWheel(label,value,min,max,onChange,{id})` renders a horizontal engraved
thumbwheel. Drag left/right, scroll while hovering, or focus and use arrow keys.
Wheel/key steps are 1% of the range; Ctrl-wheel retains desktop scaling.
`addScrollWheel(id,...)` supplies an explicit ID. Update with
`app.modifyScrollWheel(id).setValue(75).setMin(30).setMax(200).endModify()`.

`fileBar(value,onChange,{id,text:'File:',onClick:open})` edits a file path.
`onChange(path)` receives edits; `onClick(path)` receives Enter/Open. Your handler
performs the actual file operation. `addFileBar(id,...)` is also available.
Use `app.modifyFileBar(id).setValue('/mnt/android').endModify()`.

Build menus with `startMenuBar(options)` / `endMenuBar()`, `startMenu(text,options)` /
`endMenu()`, `menuItem(text,onClick,options)` and `separator(options)`.
Menu bars contain menus; menus contain items, separators or submenus.
Typed modifiers: `modifyMenuBar`, `modifyMenu`, `modifyMenuItem`, `modifySeparator`.
Setters, hide/show/delete/insert/move and endModify work as for other widgets.
See embedded read-only **demos/Controls-bars.ts** for a complete example.

### Async resources and vnet0

Navigator HTTP, TypeScript fetch and HTTP image widgets pass through the shared virtual
network driver. Open **Network Monitor** from Internet or System to see requests,
HTTP states, payload bytes, timings and throughput, or set offline/host blocks.
Blocks include subdomains and redirects. Policy/history last for this application
session. This records application HTTP activity, not OS packets. The latest 512
records omit URL queries/fragments, headers and bodies. Submitted bytes measure
payload submitted to the driver, not confirmed wire delivery.

`await fetch(url,{method,headers,body,signal})` supports HTTP/HTTPS and
GET/HEAD/POST/PUT/PATCH/DELETE/OPTIONS. Body accepts strings, ArrayBuffers and typed
arrays. Responses expose url/status/ok/headers/bodyUsed and async text(), json(),
bytes(), arrayBuffer(). Consume the body once. HTTP errors resolve with ok=false;
transport and policy errors reject. Text is UTF-8; statusText is empty.
Use AbortController and pass its signal, then controller.abort() to cancel.
This is a native client subset: no DOM, page script execution, cookie jar,
streaming or browser CORS emulation.

`await resources.readText(pathOrUrl)`, `readBytes(pathOrUrl)`, and
`loadImage(pathOrUrl)` accept optional `{signal}`. Relative paths resolve beside
the script; built-ins stay read-only. readBytes returns Uint8Array. loadImage
returns `{source,width,height}`. Display using `app.image(source,{id,height:160})`
or `app.modifyImage(id).setSource(source).endModify()`. Image widgets also accept
absolute VFS/HTTP paths and decode asynchronously.

`await require.async('./module.ts')` loads relative CommonJS modules sharing the
regular require cache; nested importers also have .async. Avoid cyclic async
module dependencies. `await irix.wasm.loadAsync('./math.wasm')` reads the binary
asynchronously before instantiation. Synchronous APIs remain for compatibility.

Limits: eight active HTTP transfers application-wide, eight resource requests per
script, 1 MiB per TypeScript resource/request body, eight redirects, 25 seconds total HTTP
timeout. Native image caches have separate bounds. Cancellation discards pending
completion; a blocked socket may take up to the timeout to return. Closing the
last script window or stopping cancels its resources. Promise jobs run in bounded
turns to preserve input responsiveness. Always catch async failures. See embedded
**demos/Network-fetch.ts**; it starts traffic only when Fetch/Open is pressed.


## TypeScript compilation

All scripts and local modules use .ts. Oxc compiles on the execution worker. Jot
checks syntax in the background 350 ms after typing pauses; checks never execute
code. Compiler diagnostics name the source file, line and column. Run TS (or
Ctrl+Enter) compiles and executes; Stop TS terminates the run.

Interfaces, type aliases, annotations, generics, assertions, enums and namespaces
are supported by Oxc. This is compilation and syntax checking, not full semantic
type checking or autocomplete. Runtime modules use require('./helper.ts'),
require.async('./helper.ts') and module.exports. Type-only imports are erased.
Runtime ES imports/exports receive an explanatory compiler error. Use async
functions for await; top-level await is not supported by the script host.

Global API declarations are embedded in Documents/vibe-irix.d.ts. They describe
the fluent controls, modifiers, fetch, resources and WASM interfaces for generation
and external editors. Typed-controls.ts demonstrates typed state and callbacks.

## Native window management

`modifyWindow(id)` now returns a dedicated WindowModification, separate from
widget modifiers. The setters commit at endModify; native state arrives asynchronously.

```ts
app.modifyWindow('preview')
  .setPosition(200,100).setSize(640,480)
  .setMinSize(320,200).setMaxSize(1200,900)
  .setResizable(true).endModify();
app.modifyWindow('preview').maximize().endModify(); // expand() is an alias
app.modifyWindow('preview').restore().endModify();
```

Actions: minimize, maximize/expand, restore, focus (raise), lower, center, hide,
show. Stage at most one action per modifier; setters can be combined with it.
Convenience app.minimizeWindow/maximizeWindow/restoreWindow/focusWindow/
hideWindow/showWindow are also available. Dimensions and positions use desktop
logical units. Width/height are outer window dimensions; onResize reports the
content area. The native viewport and min/max constraints remain authoritative.

Setters also include setDesk(0..3), setSticky(bool), setOwner(windowId|null),
setModal(bool). Creation accepts x/y, minSize/maxSize pairs, visible/resizable,
desk/sticky and owner/modal. Owned tools follow their parent's desk and visibility;
owned modal tools block their parent. Ownership is restricted to the same script
run and cycles are rejected. Closing an owner closes its owned windows.

`app.getWindowState(id)` returns the last acknowledged x/y/width/height, state
(normal/minimized/maximized), visible, focused, desk, sticky and constraints.
Creation options and onStateChange/onMove/onFocus/onBlur callbacks report native
changes, including actions through the chrome. Set handlers with typed setters.
`onBeforeClose:()=>false` vetoes closing; onClose runs after closure. The veto is
synchronous. To prompt, veto then open an owned dialog; its confirmation can set a
flag and call app.closeWindow again. Stop/rerun and owner teardown force cleanup.
See demos/Window-manager.ts.

## Canvas and reusable custom controls

Use `app.canvas(id,paint,{height,onInput,text})` for a vector drawing region, or
registerControl<P>(name,{paint,onInput}) followed by customControl(name,id,props,
options) for reusable controls. Native controls and canvases share Clay layout,
clipping and desktop scaling. Supply text as an accessibility label.

Paint receives (ctx,{width,height},props). ctx is a recorded vector Canvas-like
API, not a browser CanvasRenderingContext2D. It supports paths, cubic curves,
arcs, fills/strokes, rectangles, text, images, transforms, save/restore and clipRect.
Use hexadecimal #RRGGBB/#RRGGBBAA colors, or black/white/red/green/blue/transparent.
Text uses fontSize and a top-left anchor. clipRect and images use transformed
axis-aligned bounds; text rotation, arbitrary path clipping, compound fill holes,
compositing, pixel readback and browser font measurement are not implemented.
Images load asynchronously through the shared resource cache and retain aspect
ratio within their bounds. Prefer await resources.loadImage before drawing.

Paint is pure: record commands from state; update state in handlers. Use
modifyCanvas/modifyCustomControl(id).setProps(...).endModify(), setOnPaint,
setOnInput, and ordinary widget setters/hide/delete operations. invalidate(id)
requests fresh drawing in the next returned snapshot. For animation use
app.requestFrame(milliseconds=>{...; app.invalidate(id);}); it is one-shot and
can be cancelled with cancelFrame(handle). Schedule another frame to continue;
Stop cancels the run. Frames are worker-driven, not guaranteed display-vsync.

Input events include resize, pointerDown/Move/Up/Cancel, wheel, keyDown/Up, text
and contextMenu. Pointer coordinates and deltas are local logical units. Pointer
capture lasts through release outside the canvas. Touch/pen metadata and pressure
are provided when the host supplies them. Long-press uses the shell's context
click recognition. Arrow keys go to the focused canvas; Ctrl shortcuts remain
with the desktop. Native text fields remain the choice for Android IME editing.

Limits: 4096 commands, 512 vertices per path, 8192 vertices and 32 saved states per canvas, 64 queued
frame callbacks per run, with existing script/window limits. See Canvas-controls.ts
for a reusable dial with drag, wheel and keyboard input.

getWindows() lists this run's named windows and their last acknowledged states;
getActiveWindow() returns the focused window ID in this run, or null.
Canvas-animation.ts demonstrates frame scheduling with Pause/Resume and cleanup.

Custom onInput receives (event,props,id,windowId). When reusing an ID in multiple
windows, pass windowId to modifyCustomControl(id,windowId) to select the instance.

## Early OpenGL-style canvas widgets and script settings

`const graphics = require('irix:gl')` imports the same module as global `gl`.
Inside a canvas/custom-control paint callback use `graphics.createContext(canvas,
size)` or `canvas.getContext('gl')`. Every paint gets fresh state. Use
`begin(TRIANGLES)`, `color3f`, `vertex3f`, `end`; matrix operations use OpenGL's
column-major, post-multiply convention and `rotatef` takes degrees. Both
MODELVIEW and PROJECTION have separate 32-entry stacks. `ortho` and `frustum`
project into the canvas; clipping occurs against all six homogeneous clip planes.
Canvas input, resizing, invalidation and fluent modification work unchanged.

This is a bounded early-OpenGL-style subset, **not a conformant OpenGL 1.x or
WebGL implementation**. Points, lines, line loops/strips, triangles, triangle
strips/fans and quads are supported. Triangle vertex colors interpolate through
the native mesh renderer. Lines use the first endpoint's color. Geometry draws
in submission order: no depth buffer, lighting, textures, shaders, GLU or native
GL handles. No `enable(DEPTH_TEST)` exists. The existing Canvas image API remains
available. Up to 4096 submitted GL vertices per context and 8192 resulting canvas
vertices per widget are allowed. Pair every begin/end and push/pop. Recreate the
context each paint; do not retain it across frames. See `demos/GL-workstation.ts`.
The historical API model is documented by the
[Khronos legacy OpenGL reference](https://wikis.khronos.org/opengl/Legacy_OpenGL).

`const settings = require('irix:settings')` provides:

- `getOS('uiScale')`, `getOS('slowMode')`, `getOS('animationSpeed')`: current desktop
  values, read-only through this module; unknown keys return null.
- `get('angle', 25)`, `set('angle', 30)`, `delete('angle')`: only this executable's
  resource namespace. JSON values, 16 KiB per value, 256 KiB across all script
  resources. Keys contain letters, digits, underscores or hyphens (1–80 chars).
- `executableKey`: lossless hex encoding of the normalized virtual executable
  path, assigned by Rust. Imported modules share their caller's namespace.
  Renaming/moving an executable gives it a new namespace; same-path instances
  intentionally share values. Calling `set('uiScale', ...)` writes an app value,
  never the OS setting. There is no caller-supplied namespace argument.

Desktop preferences and script resources live together in `.Xdefaults` under the
writable Vibe IRIX platform directory. Example:

```text
! X resource-style syntax; Vibe IRIX values use JSON literals.
VibeIrix*uiScale: 0.750
VibeIrix*slowMode: true
VibeIrix*animationSpeed: 0.250
VibeIrixApp*2f746d702f612e7473*angle: 30
```

`set` updates shared memory immediately; the desktop autosaves after 0.5 seconds
of inactivity. It is not a successful disk-flush acknowledgement. Storage errors
appear in the desktop notice and are retried; without a writable mount settings
remain in memory. Browser directory writes follow the async browser storage
adapter. This settings API restricts its own writes; it is not a general security
sandbox for scripts that have separately granted filesystem access.
For animations, multiply elapsed time by `getOS('animationSpeed')` when
`getOS('slowMode')` is true. Do not scale input response or wall-clock time.

`demos/GLTeapot.ts` is a larger example: it loads `teapot-mesh.ts` as a normal
module, draws a rotating solid/wireframe Utah teapot, shades and sorts triangles
in TypeScript, and reads desktop Slow mode every frame. It appears as `glteapot`
in the Icon Catalog and Toolchest, without requiring an editor window. Its
original icon is credited to BeOS/Haiku; this is an added cross-workstation demo,
not a claim that Haiku's GLTeapot shipped with IRIX.

Android stores the same X-resources settings in visible `Xdefaults` in the granted
storage folder (`/mnt/android/Xdefaults` in the desktop), importing an existing
`.Xdefaults` on first use. Other platforms retain `.Xdefaults`.
