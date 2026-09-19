// Reusable custom control: vector painting + local pointer/wheel/key input.
interface DialProps {value:number;}
app.registerControl<DialProps>('dial',{
 paint(ctx:CanvasContext,size:CanvasSize,props:DialProps):void {
   ctx.fillStyle='#c1c1b5';ctx.fillRect(0,0,size.width,size.height);
   const x=size.width/2,y=size.height/2,r=Math.min(x,y)-26;
   ctx.fillStyle='#41464d';ctx.beginPath();ctx.arc(x,y,r,0,Math.PI*2);ctx.fill();
   ctx.strokeStyle='#e6e6da';ctx.lineWidth=3;ctx.stroke();
   const angle=(props.value/100*1.5+0.75)*Math.PI;
   ctx.strokeStyle='#2cf5e2';ctx.lineWidth=5;ctx.beginPath();ctx.moveTo(x,y);ctx.lineTo(x+Math.cos(angle)*r*0.8,y+Math.sin(angle)*r*0.8);ctx.stroke();
   ctx.fillStyle='#ffffff';ctx.fontSize=20;ctx.fillText(String(Math.round(props.value)),x-12,y+18);
 },
 onInput(event:CanvasEvent,props:DialProps,id:string):void {
   let delta=0;
   if(event.type==='pointerMove'&&event.dragging)delta=event.dx-event.dy;
   if(event.type==='wheel')delta=Math.sign(event.dy)*3;
   if(event.type==='keyDown')delta=event.key==='ArrowRight'?1:event.key==='ArrowLeft'?-1:0;
   if(delta){const value=Math.max(0,Math.min(100,props.value+delta));app.modifyCustomControl(id).setProps({value}).endModify().modifyLabel('level').setText(`Level: ${Math.round(value)}`).endModify();}
 }
});
app.startWindow('canvas',{title:'Canvas Custom Controls',width:520,height:470})
 .addLabel('level','Level: 50')
 .customControl('dial','dial',{value:50},{height:280,text:'Level dial'})
 .label('Drag, scroll, or focus the dial and press left/right.')
 .button('Reset',()=>app.modifyCustomControl('dial').setProps({value:50}).endModify().modifyLabel('level').setText('Level: 50').endModify())
.endWindow();
