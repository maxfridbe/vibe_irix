// Immediate-mode GL widgets on the same canvas/input API as other custom controls.
const graphics: GLModule = require('irix:gl');
const settings: ScriptSettings = require('irix:settings');
const saved = Number(settings.get('angle', 25));
let angle = Number.isFinite(saved) ? saved : 25;
function turn(delta: number): void {
  angle = (angle + delta + 360) % 360;
  settings.set('angle', angle);
  app.invalidate('scene');
}
app.startWindow('gl-demo', {title:'GL Workstation — saved orientation',width:580,height:490})
 .label('Early OpenGL-style vectors • drag, wheel, or arrow keys')
 .canvas('scene', (canvas: CanvasContext, size: CanvasSize) => {
   const g = graphics.createContext(canvas, size); // also canvas.getContext('gl')
   g.clearColor(0.035,0.055,0.10,1); g.clear(g.COLOR_BUFFER_BIT);
   g.matrixMode(g.PROJECTION); g.ortho(-1.5*size.width/size.height,1.5*size.width/size.height,-1.5,1.5,-5,5);
   g.matrixMode(g.MODELVIEW); g.rotatef(22,1,0,0); g.rotatef(angle,0,1,0);
   // Colored triangle: hardware-interpolated vertex colors through Rust's canvas mesh.
   g.begin(g.TRIANGLES);
   g.color3f(0.17,0.96,0.89); g.vertex3f(-0.9,-0.65,0);
   g.color3f(0.15,0.39,0.93); g.vertex3f(0.9,-0.65,0);
   g.color3f(0.66,0.33,0.97); g.vertex3f(0,0.95,0);
   g.end();
   // Wireframe uses drawing order; this subset has no depth buffer.
   const v=[[-1,-1,-0.5],[1,-1,-0.5],[1,1,-0.5],[-1,1,-0.5],[-1,-1,0.5],[1,-1,0.5],[1,1,0.5],[-1,1,0.5]];
   g.color3f(0.75,0.9,0.95);g.lineWidth(2);g.begin(g.LINES);
   for(const [a,b] of [[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,7],[7,4],[0,4],[1,5],[2,6],[3,7]]){
     g.vertex3f(v[a][0],v[a][1],v[a][2]);g.vertex3f(v[b][0],v[b][1],v[b][2]);
   }
   g.end();
 }, {width:'grow',height:'grow',onInput:(event:CanvasEvent)=>{
   if(event.type==='pointerMove'&&event.dragging)turn(event.dx);
   if(event.type==='wheel')turn(Math.sign(event.dy)*5);
   if(event.type==='keyDown'&&event.key==='ArrowRight')turn(5);
   if(event.type==='keyDown'&&event.key==='ArrowLeft')turn(-5);
 }})
 .label(`OS scale: ${settings.getOS('uiScale') ?? 1}; orientation saved in .Xdefaults`)
 .button('Reset orientation',()=>turn(25-angle))
.endWindow();
