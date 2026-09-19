// Utah teapot, implemented entirely with the public GL/canvas/settings APIs.
const settings: ScriptSettings = require('irix:settings');
const triangles: number[][][] = require('./teapot-mesh');
let yaw=Number(settings.get('yaw',25)),pitch=Number(settings.get('pitch',-15));
if(!Number.isFinite(yaw))yaw=25;if(!Number.isFinite(pitch))pitch=-15;
let spinning=true,wire=false,last=0;
function rotation(): (p:number[])=>number[] {
 const a=yaw*Math.PI/180,b=pitch*Math.PI/180,ca=Math.cos(a),sa=Math.sin(a),cb=Math.cos(b),sb=Math.sin(b);
 return p=>{const x=p[0]*ca+p[2]*sa,z=-p[0]*sa+p[2]*ca;return [x,p[1]*cb-z*sb,p[1]*sb+z*cb];};
}
function save():void {settings.set('yaw',yaw);settings.set('pitch',pitch);}
function redraw():void {app.invalidate('teapot');}
app.startWindow('glteapot',{title:'glteapot',width:600,height:540,onClose:save})
 .startRow()
 .checkbox('Spin',true,value=>{spinning=value;save();})
 .checkbox('Wireframe',false,value=>{wire=value;redraw();})
 .button('Reset',()=>{yaw=25;pitch=-15;save();redraw();})
 .endRow()
 .canvas('teapot',(canvas:CanvasContext,size:CanvasSize)=>{
   const g=canvas.getContext('gl');g.clearColor(0.07,0.08,0.13,1);g.clear(g.COLOR_BUFFER_BIT);
   g.matrixMode(g.PROJECTION);const aspect=size.width/size.height;g.ortho(-2*aspect,2*aspect,-2,2,-10,10);
   // Painter sorting is explicit here: the portable GL subset has no depth buffer.
   const rotate=rotation();const faces=triangles.map(t=>t.map(rotate));
   faces.sort((a,b)=>a[0][2]+a[1][2]+a[2][2]-b[0][2]-b[1][2]-b[2][2]);
   for(const face of faces){
     const a=face[0],u=face[1].map((n,i)=>n-a[i]),v=face[2].map((n,i)=>n-a[i]);
     const n=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
     const length=Math.hypot(...n)||1;
     const light=0.24+0.76*Math.abs((n[0]*-.3+n[1]*.5+n[2]*.8)/length);
     g.color3f(wire?0.95:light,wire?0.62:light*.16,wire?0.45:light*.10);
     g.begin(wire?g.LINE_LOOP:g.TRIANGLES);
     for(const p of face)g.vertex3f(p[0],p[1],p[2]);
     g.end();
   }
 },{width:'grow',height:'grow',onInput:(event:CanvasEvent)=>{
   if(event.type==='pointerMove'&&event.dragging){yaw+=event.dx;pitch+=event.dy;save();redraw();}
   if(event.type==='wheel'){yaw+=Math.sign(event.dy)*5;save();redraw();}
   if(event.type==='keyDown'){
     if(event.key==='ArrowLeft')yaw-=5;if(event.key==='ArrowRight')yaw+=5;
     if(event.key==='ArrowUp')pitch-=5;if(event.key==='ArrowDown')pitch+=5;
     save();redraw();
   }
 }})
 .label('Drag / arrows: rotate • wheel: turn • desktop Slow mode applies')
.endWindow();
function frame(time:number):void {
 const dt=last?Math.min((time-last)/1000,0.1):0;last=time;
 if(spinning){const scale=settings.getOS('slowMode')?Number(settings.getOS('animationSpeed')??0.25):1;yaw=(yaw+dt*25*scale)%360;redraw();}
 app.requestFrame(frame);
}
app.requestFrame(frame);
