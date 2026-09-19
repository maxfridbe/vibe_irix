// Small runtime check. Build once; update the counter label by ID.
let clicks: number=0;
app.startWindow('hello',{title:'Hello TypeScript',width:410,height:330})
  .label('TypeScript is running.')
  .addLabel('count-label','Button presses: 0')
  .addButton('count','Click me',()=> {
    app.modifyLabel('count-label').setText(`Button presses: ${++clicks}`).endModify();
  })
  .spacer({height:'grow'})
  .button('Close',()=>app.closeWindow('hello'))
.endWindow();
console.log('Hello demo started successfully');
