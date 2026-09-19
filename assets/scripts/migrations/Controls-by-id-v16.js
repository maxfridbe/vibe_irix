// Build once. Event handlers update existing controls by ID; no render() needed.
app.startWindow('controls', {title:'Controls by ID', width:480, height:350})
  .addLabel('heading', 'Edit the name, then press Greet.')
  .addTextbox('name', 'IRIX')
  .addButton('greet', 'Greet', () => {
    app.modifyLabel('heading', 'Hello, ' + app.getValue('name') + '!');
  })
  .addButton('reset', 'Reset name', () => {
    app.modifyTextBox('name', 'IRIX');
    app.modifyLabel('heading', 'Name reset. You can type again.');
  })
  .onResize(({width,height}) => app.modifyLabel('heading', `Window: ${width} × ${height}`))
  .endWindow();
