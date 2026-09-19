// Build once. Scroll state stays native while individual controls are modified.
app.startWindow('scroll-demo', {title:'Scrolling controls', width:540, height:440})
  .label('Wheel or touch-drag the pane. Resize the window to reflow it.')
  .startScroll({id:'list', height:'grow', padding:8, gap:8});
for(let i=1;i<=40;i++) {
  app.startRow({height:44, gap:8})
    .label('Item '+i, {width:90})
    .addTextbox('entry-'+i,'Editable value '+i,undefined,{width:'grow'})
    .endRow();
}
app.endScroll()
  .button('Change first entry',()=>app.modifyTextBox('entry-1').setText('Changed by ID').endModify())
  .endWindow();
