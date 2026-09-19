// Build once. Clay handles layout; callbacks modify only the affected controls.
let count=0,nextWindow=1;
function updateGreeting() {
  app.modifyLabel('greeting').setText(`Hello ${app.getValue('name')}: ${count} clicks`).endModify();
}
app.startWindow('main',{title:'Fluent TypeScript',width:560,height:440})
  .onResize(({width,height})=> {
    app.modifyLabel('size').setText(`Client size: ${Math.round(width)} × ${Math.round(height)}`).endModify();
  })
  .onClose(()=>console.log('Main window closed'))
  .addLabel('greeting','Hello IRIX: 0 clicks')
  .startRow({gap:8})
    .addButton('count','Count +1',()=>{count++;updateGreeting();})
    .button('Another window',()=> {
      const id=`extra-${nextWindow++}`;
      app.startWindow(id,{title:'Extra',width:340,height:220})
        .label('Created from a TypeScript callback')
        .button('Close',()=>app.closeWindow(id))
      .endWindow();
    })
  .endRow()
  .addTextbox('name','IRIX',()=>updateGreeting())
  .checkbox('Enable counter',true,value=> {
    app.modifyButton('count').setEnabled(value).endModify();
  },{id:'enabled'})
  .slider('Level',40,0,100,value=> {
    app.modifyLabel('level-value').setText(`Level: ${Math.round(value)}`).endModify();
  },{id:'level'})
  .addLabel('size','Client size: Resize a corner')
  .addLabel('level-value','Level: 40')
  .spacer({height:'grow'})
  .button('Close',()=>app.closeWindow('main'))
.endWindow();
