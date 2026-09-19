// Every window command goes through the native manager.
let canClose = false;
function status(text:string):void {
  if(app.getWindows().some(window=>window.id==='manager'))app.modifyLabel('state').setText(text).endModify();
}
function change(action: string): void {
  const window = app.modifyWindow('preview');
  if(action==='minimize')window.minimize();
  if(action==='maximize')window.maximize();
  if(action==='restore')window.restore();
  if(action==='focus')window.focus();
  if(action==='center')window.center();
  if(action==='hide')window.hide();
  if(action==='show')window.show();
  window.endModify();
}
app.startWindow('manager',{title:'Window Manager API',width:480,height:460,x:25,y:60,onClose:()=>{canClose=true;}})
 .label('Control the Preview window:')
 .startRow().button('Minimize',()=>change('minimize')).button('Expand',()=>change('maximize')).button('Restore',()=>change('restore')).endRow()
 .startRow().button('Focus',()=>change('focus')).button('Center',()=>change('center')).button('Hide',()=>change('hide')).button('Show',()=>change('show')).endRow()
 .button('Move and resize',()=>app.modifyWindow('preview').setPosition(520,100).setSize(520,340).endModify())
 .checkbox('Allow Preview to close',false,(value:boolean)=>{canClose=value;})
 .button('Close Preview',()=>app.closeWindow('preview'))
 .addLabel('state','Waiting for native state…')
.endWindow();
app.startWindow('preview',{
 title:'Preview',width:480,height:300,x:540,y:80,minSize:[320,220],maxSize:[1000,700],
 onBeforeClose:()=>canClose,
 onStateChange:(state:WindowState)=>status(`${state.state} • ${Math.round(state.x)}, ${Math.round(state.y)} • ${Math.round(state.width)} × ${Math.round(state.height)} • focused: ${state.focused}`),
 onClose:()=>status('Preview closed')
})
 .label('Drag or resize me. Native chrome changes report back to TypeScript.')
 .label('Closing is vetoed until you enable Allow Preview to close.')
 .button('Open modal tool',()=>{
   app.startWindow('tool',{title:'Owned modal tool',owner:'preview',modal:true,width:340,height:220,x:570,y:260})
     .label('The Preview is blocked while this tool is open.')
     .button('Done',()=>app.closeWindow('tool'))
   .endWindow();
 }).endWindow();
