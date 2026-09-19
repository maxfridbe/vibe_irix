// Retained widget operations: no render loop or window reconstruction.
let nextRow=0, notice=0, lastNotice=null;
function addRow() {
  const id='row-'+(++nextRow);
  app.appendTo('items')
    .startRow({id,height:44,gap:8})
      .addTextbox(id+'-text','Editable item '+nextRow,undefined,{width:'grow'})
      .button('Delete',()=>app.modifyRow(id).delete().endModify(),{width:80})
    .endRow()
  .endInsert();
}
function insertNotice() {
  lastNotice='notice-'+(++notice);
  app.insertAfter('heading').addLabel(lastNotice,'Inserted after the heading: '+notice).endInsert();
}
app.startWindow('dynamic',{title:'Dynamic widgets',width:620,height:480})
  .addLabel('heading','Hide, show, insert and delete widgets by ID.')
  .startRow({gap:6})
    .button('Add item',addRow)
    .button('Hide list',()=>app.modifyScroll('list').hide().endModify())
    .button('Show list',()=>app.modifyScroll('list').show().endModify())
  .endRow()
  .startRow({gap:6})
    .button('Insert notice',insertNotice)
    .button('Delete latest notice',()=>{if(lastNotice){app.deleteWidget(lastNotice);lastNotice=null;}})
  .endRow()
  .startScroll({id:'list',height:'grow',padding:8})
    .startColumn({id:'items',gap:8}).endColumn()
  .endScroll()
.endWindow();
addRow();
addRow();
