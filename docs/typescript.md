> Scripts are now compiled by native Oxc before execution. Jot offers live syntax
> checks; full type checking is not included. Generated code stays internal.
> See [the current TypeScript contract](LLM-SCRIPTING.md) and
> [global declarations](vibe-irix.d.ts) for the complete current API.

# TypeScript on the virtual desktop

Open Jot and press **TS example**, or open
`/usr/people/guest/Documents/Fluent-demo.ts` in Directory View. Files ending in
`.ts` or `.mjs` receive lexical syntax highlighting. **Run TS** or **Ctrl+Enter**
runs the current buffer, including unsaved edits. **Stop TS** closes that run's
windows and discards its context. Running again starts a fresh context.
**Ctrl+S** saves to the shared virtual filesystem.

The editor displays `console.log`, `console.warn`, `console.error` and execution
errors below the source. Source, editor buffers and virtual files can be saved in
a session. Executable contexts and script windows do not resume on session load.

The bundled example uses the fluent `app` API documented in the complete
[LLM scripting contract](LLM-SCRIPTING.md). The declarative `irix` API below
remains supported. On Android, use **New TS → Paste script → Run TS**.

```js
let clicks=0;
app.startWindow('main',{title:'My TypeScript app',width:480,height:320})
  .addLabel('counter','Clicked 0 times')
  .addButton('increment','Increment',()=> {
    app.modifyLabel('counter').setText(`Clicked ${++clicks} times`).endModify();
  })
  .addLabel('size','')
  .spacer({height:'grow'})
  .button('Close',()=>app.closeWindow('main'))
  .onResize(({width,height})=> {
    app.modifyLabel('size').setText(`Client area: ${width} × ${height}`).endModify();
  })
  .onClose(()=>console.log('Closed from window chrome'))
.endWindow();
```

## Windows and events

`irix.createWindow({title, width, height, content, onResize, onClose})` returns a
window object. Initial width and height describe the outer window in logical
pixels. The host uses normal shell chrome, focus, desks, dragging and resizing.

- `window.setContent(node)` replaces the layout tree.
- `window.setTitle(text)` changes the title.
- `window.close()` removes the window.
- Assign `window.onResize = ({width,height}) => ...` for client-area dimensions.
  It fires on initial display and when that area changes, including maximizing
  and viewport constraints. Moving a window alone does not trigger it.
- Assign `window.onClose = () => ...` for user closure through shell chrome.
  Calling `window.close()` directly does not invoke this hook. Stopping the
  script ends its windows without running callbacks.

Callbacks retain TypeScript closure state and can create additional windows.
Build each window once. Update affected controls with fluent modifiers; Clay
recalculates geometry automatically. For changing lists, replace only the list
column via modifyColumn(id).setChildren(nodes).endModify(). The UI sends events
to the worker and applies its resulting declarations on subsequent frames.

## Controls and layout

`irix.row(children, options)` and `irix.column(children, options)` create layout
containers. Plain `{type:"row", children:[...]}` declarations work too. The native
Rust Clay module computes their geometry.

| Type | Properties and callback |
| --- | --- |
| `label` | `text` |
| `button` | `text`, `onClick()` |
| `textfield` | string `value`, `onChange(value)` |
| `checkbox` | `text`, boolean `value`, `onChange(value)` |
| `slider` | `text`, numeric `value`, `min`, `max`, `onChange(value)` |
| `spacer` | layout dimensions |
| `row`, `column` | `children`, `gap`, `padding` |

Every node accepts `id`, `enabled`, `width` and `height`. Dimensions accept
logical pixel numbers, `"grow"`, `"fit"`, or percentages such as `"50%"`.
Widths grow by default. Leaf heights follow the shell's compact/touch control
height; containers fit their children, and the root fills the client area.
Use a growing spacer to anchor a control at the opposite edge. Excess content
is clipped to the window; scroll containers are not part of this first API.

IDs must be unique within a window. Explicit IDs preserve text-field focus and
callback routing when children are reordered. Without an explicit ID, the
node's position in the tree is its identity. Input values are ordinary TS
values, not code evaluated from strings.

## Runtime boundary

[Boa 0.21.1](https://docs.rs/boa_engine/0.21.1/boa_engine/) supplies the embedded
ECMAScript engine. Each editor run has its own worker thread and context. Rust
receives validated JSON UI declarations; application code cannot directly
borrow desktop internals. Geometry, rendering and callbacks are separate modules.

The current API executes synchronous scripts and callbacks. Browser DOM, Node.ts
APIs, network/host filesystem access, ES module imports, timers and Promise job
scheduling are not exposed. `.mjs` files highlight correctly but Run TS currently
uses script evaluation, not ES-module loading. Highlighting covers keywords,
comments, strings/templates and numbers; it is lexical, not a language server.

Source is limited to 1 MB, UI snapshots to 2 MB, and a run to 16 windows with
512 nodes per window and 24 layout levels. The engine limits loop iterations,
recursion and VM stack size. These are responsiveness safeguards, not a hardened
security sandbox or a process memory/time quota. Stop detaches a busy worker;
it exits when execution returns or hits an engine limit.

Native Linux is tested and Android is packaged with the same threaded runtime.
Physical Android, macOS and Windows validation remains pending. A browser worker
adapter remains necessary for web execution.


## WebAssembly

`irix.wasm.load(bytes)` loads standalone binary modules through the Wasmi
interpreter. `require('./sqlite.ts')` loads the example SQLite wrapper as a regular local module.
See [the API contract](LLM-SCRIPTING.md#webassembly-and-the-example-sqlite-module) and
[database demo](../demos/Database.ts). Local CommonJS-style require is supported; browser loaders and ES module imports are not.
