// Inspect math.js to see raw irix.wasm exports and memory calls.
const math = require('./math.js');
app.startWindow('wasm-basics',{title:'WASM basics',width:460,height:300})
  .addLabel('answer', 'WASM add(20, 22) = ' + math.add(20,22))
  .addTextbox('message', 'Hello from WASM memory')
  .addButton('echo','Round-trip UTF-8 memory',()=> {
    app.modifyLabel('answer').setText(math.echo(app.getValue('message'))).endModify();
  })
  .onClose(()=>math.close())
  .endWindow();
