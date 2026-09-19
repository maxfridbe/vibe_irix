// Run with Ctrl+Enter. Drag a corner to exercise onResize.
let count = 0;
let name = "IRIX";
let enabled = true;
let level = 40;
let dimensions = "Resize this window";
const app = irix.createWindow({title:"JavaScript Controls", width:580, height:420});
function render() {
  app.setContent(irix.column([
    {type:"label", text:`Hello ${name} — ${count} clicks`},
    irix.row([
      {type:"button", id:"count", text:"Count +1", enabled,
       onClick() { count++; render(); }},
      {type:"button", text:"New window", onClick() {
        irix.createWindow({title:"Created from a JS callback", content:irix.column([
          {type:"label",text:"This is another real shell window."}
        ],{padding:12})});
      }}
    ]),
    {type:"textfield", id:"name", value:name,
     onChange(value) { name=value; render(); }},
    {type:"checkbox", text:"Enable counter", value:enabled,
     onChange(value) { enabled=value; render(); }},
    {type:"slider", text:"Level", min:0, max:100, value:level,
     onChange(value) { level=value; render(); }},
    {type:"label",text:dimensions},
    {type:"spacer",height:"grow"},
    {type:"button",text:"Close",onClick() { app.close(); }}
  ],{padding:12,gap:8}));
}
app.onResize = ({width,height}) => {
  dimensions = `Content: ${Math.round(width)} × ${Math.round(height)} logical pixels`;
  render();
};
app.onClose = () => console.log("Window closed");
render();
console.log("Demo started");
