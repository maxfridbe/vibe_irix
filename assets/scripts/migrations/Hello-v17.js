// Small runtime check: no WASM or filesystem access.
let clicks=0;
function render() {
  app.startWindow('hello',{title:'Hello JavaScript',width:410,height:330})
    .label('JavaScript is running.')
    .label(`Button presses: ${clicks}`)
    .button('Click me',()=>{clicks++;render();},{id:'count'})
    .spacer({height:'grow'})
    .button('Close',()=>app.closeWindow('hello'))
  .endWindow();
}
render();
console.log('Hello demo started successfully');
