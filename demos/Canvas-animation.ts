let running = true;
let frame = 0;
function tick(milliseconds: number): void {
  if(!running)return;
  app.modifyCanvas('scope').setProps({phase:milliseconds/1000}).endModify();
  frame=app.requestFrame(tick);
}
app.startWindow('scope-window',{title:'Vector Scope — Canvas Animation',width:600,height:360,onClose:()=>{running=false;app.cancelFrame(frame);}})
 .canvas('scope',(ctx:CanvasContext,size:CanvasSize,props:{phase:number})=>{
   ctx.fillStyle='#182925';ctx.fillRect(0,0,size.width,size.height);
   ctx.save();ctx.clipRect(10,10,size.width-20,size.height-20);
   ctx.strokeStyle='#38564c';ctx.lineWidth=1;
   for(let x=10;x<size.width;x+=30){ctx.beginPath();ctx.moveTo(x,10);ctx.lineTo(x,size.height-10);ctx.stroke();}
   ctx.strokeStyle='#2cf5a2';ctx.lineWidth=2;ctx.beginPath();
   for(let i=0;i<=180;i++){
     const x=i/180*size.width,y=size.height/2+Math.sin(i/180*Math.PI*6-props.phase*2)*size.height*0.3;
     if(i===0)ctx.moveTo(x,y);else ctx.lineTo(x,y);
   }
   ctx.stroke();ctx.restore();ctx.fillStyle='#e4efdd';ctx.fontSize=14;ctx.fillText('vnet vector scope',16,16);
 },{height:'grow',props:{phase:0}})
 .button('Pause / Resume',()=>{running=!running;if(running)frame=app.requestFrame(tick);else app.cancelFrame(frame);})
.endWindow();
frame=app.requestFrame(tick);
