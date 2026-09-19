// In-memory checklist; no database dependency.
let next=3,entry='',items=[{id:1,text:'Try the calculator',done:false},{id:2,text:'Run the SQLite demo',done:false}];
function render() {
  app.startWindow('todo',{title:'Checklist',width:550,height:540})
    .label('Checklist — kept for this script run')
    .startRow({gap:8})
      .textField(entry,value=>{entry=value;render();},{id:'entry'})
      .button('Add',()=>{
        if(entry.trim()&&items.length<6){items.push({id:next++,text:entry.trim(),done:false});entry='';}
        render();
      },{width:80})
    .endRow();
  for(const item of items) {
    app.startRow({gap:8})
      .checkbox(item.text,item.done,value=>{item.done=value;render();},{id:`item-${item.id}`})
      .button('Remove',()=>{items=items.filter(value=>value.id!==item.id);render();},{id:`remove-${item.id}`,width:90})
    .endRow();
  }
  app.spacer({height:'grow'})
    .label(`${items.filter(item=>item.done).length} of ${items.length} complete (maximum 6 items)`)
  .endWindow();
}
render();
