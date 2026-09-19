// Paste into Jot, choose a .js filename, then Run JS.
let count = 0;
let name = "IRIX";
let enabled = true;
let level = 40;
let size = "Resize a corner";
function render() {
  app.startWindow("main", {title:"Fluent JavaScript", width:560, height:440})
    .onResize(({width,height}) => {
      size = `${Math.round(width)} × ${Math.round(height)}`;
      render();
    })
    .onClose(() => console.log("Main window closed"))
    .label(`Hello ${name}: ${count} clicks`)
    .startRow({gap:8})
      .button("Count +1", () => {count++; render();}, {id:"count", enabled})
      .button("Another window", () => {
        app.startWindow("extra", {title:"Extra", width:340, height:220})
          .label("Created from a JavaScript callback")
          .button("Close", () => app.closeWindow("extra"))
        .endWindow();
      })
    .endRow()
    .textField(name, value => {name=value; render();}, {id:"name"})
    .checkbox("Enable counter", enabled, value => {enabled=value; render();})
    .slider("Level", level, 0, 100, value => {level=value; render();})
    .label(`Client size: ${size}`)
    .spacer({height:"grow"})
    .button("Close", () => app.closeWindow("main"))
  .endwindow();
}
render();
