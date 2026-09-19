// Resize changes just the size label; the native layout automatically follows.
let count=0;
app.startWindow('window-demo',{title:'TypeScript Controls',width:580,height:420})
  .addLabel('count-label','Clicked 0 times')
  .addButton('count','Count +1',()=> {
    app.modifyLabel('count-label').setText(`Clicked ${++count} times`).endModify();
  })
  .addLabel('dimensions','Resize this window')
  .startRow({gap:8})
    .addButton('compact','Compact',()=> {
      app.modifyWindow('window-demo').setWidth(420).setHeight(320).endModify();
    })
    .addButton('wide','Wide',()=> {
      app.modifyWindow('window-demo').setWidth(680).setHeight(420).endModify();
    })
  .endRow()
  .spacer({height:'grow'})
  .button('Close',()=>app.closeWindow('window-demo'))
  .onResize(({width,height})=> {
    app.modifyLabel('dimensions')
      .setText(`Content: ${Math.round(width)} × ${Math.round(height)} logical pixels`)
      .endModify();
  })
  .onClose(()=>console.log('Window closed'))
.endWindow();
console.log('Demo started');
