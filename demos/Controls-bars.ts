// Build once. Events modify existing controls by ID.
function status(text) { app.modifyLabel('status').setText(text).endModify(); }
function open(path) { status('Selected: '+path); }
app.startWindow('bars',{title:'IRIX Controls',width:640,height:340})
  .startMenuBar({id:'menus'})
    .startMenu('File',{id:'file'})
      .menuItem('Open path',()=>open(app.getValue('path')),{id:'open'})
      .separator()
      .menuItem('Close',()=>app.closeWindow('bars'))
    .endMenu()
    .startMenu('View')
      .menuItem('Reset scale',()=>app.modifyScrollWheel('scale').setValue(100).endModify().modifyLabel('amount').setText('Scale: 100%').endModify())
      .menuItem('Hide status',()=>app.hide('status'))
      .menuItem('Show status',()=>app.show('status'))
    .endMenu()
  .endMenuBar()
  .fileBar('/usr/people/guest/demos',path=>status('Editing: '+path),{id:'path',onClick:open})
  .addLabel('amount','Scale: 100%')
  .scrollWheel('Scale',100,30,200,value=>app.modifyLabel('amount').setText('Scale: '+Math.round(value)+'%').endModify(),{id:'scale',height:36})
  .label('Drag the drum left/right, scroll over it, or focus it and use arrow keys.')
  .addLabel('status','File menus and the path bar call your TypeScript handlers.')
.endWindow();
