// Build once. Event handlers update existing controls by ID; no render() needed.
app.startWindow('controls', {title:'Controls by ID', width:480, height:350})
  .addLabel('heading', 'Edit the name, then press Greet.')
  .addTextbox('name', 'IRIX')
  .addButton('greet', 'Greet', () => {
    app.modifyLabel('heading').setText('Hello, ' + app.getValue('name') + '!').endModify();
  })
  .addButton('reset', 'Reset name', () => {
    app.modifyTextBox('name').setValue('IRIX').endModify();
    app.modifyLabel('heading').setText('Name reset. You can type again.').endModify();
  })
  .onResize(({width,height}) => app.modifyLabel('heading').setText(`Window: ${width} × ${height}`).endModify())
  .endWindow();
