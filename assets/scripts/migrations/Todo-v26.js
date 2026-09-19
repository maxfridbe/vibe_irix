// Build the window once; replace only the item list when items are added/removed.
let next=3,items=[{id:1,text:'Try the calculator',done:false},{id:2,text:'Run the WASM basics demo',done:false}];
function updateSummary() {
  app.modifyLabel('summary')
    .setText(`${items.filter(item=>item.done).length} of ${items.length} complete (maximum 6 items)`)
    .endModify()
    .modifyButton('add').setEnabled(items.length<6).endModify();
}
function updateList() {
  const rows=items.map(item=>irix.row([
    {type:'checkbox',id:`item-${item.id}`,text:item.text,value:item.done,
      onChange(value) {item.done=value;updateSummary();}},
    {type:'button',id:`remove-${item.id}`,text:'Remove',width:90,
      onClick() {items=items.filter(value=>value.id!==item.id);updateList();}}
  ],{gap:8}));
  app.modifyColumn('items').setChildren(rows).endModify();
  updateSummary();
}
app.startWindow('todo',{title:'Checklist',width:550,height:540})
  .label('Checklist — kept for this script run')
  .startRow({gap:8})
    .addTextbox('entry','')
    .addButton('add','Add',()=> {
      const entry=app.getValue('entry').trim();
      if(!entry||items.length>=6)return;
      items.push({id:next++,text:entry,done:false});
      app.modifyTextBox('entry').setValue('').endModify();
      updateList();
    },{width:80})
  .endRow()
  .startColumn({id:'items',gap:8}).endColumn()
  .spacer({height:'grow'})
  .addLabel('summary','')
.endWindow();
updateList();
