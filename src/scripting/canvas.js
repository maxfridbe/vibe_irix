// Canvas-like vector display lists. The worker records; Rust paints and clips.
const __canvas=(()=>{
  const frames=new Map();let next=1;
  function recorder(size) {
    const commands=[];let path=[];let current=[];let stack=[];
    let state={matrix:[1,0,0,1,0,0],fillStyle:'#000000',strokeStyle:'#000000',lineWidth:1,fontSize:14};
    function point(x,y){const [a,b,c,d,e,f]=state.matrix;return [a*x+c*y+e,b*x+d*y+f];}
    function emit(command){if(commands.length>=4096)throw Error('Canvas command limit');commands.push(command);}
    const ctx={
      glLine(points,color,width){emit({op:"path",points,stroke:color,width});},
      mesh(points,colors){emit({op:"mesh",points:points.map(p=>[...p]),colors:colors.map(c=>[...c])});},
      getContext(kind,dimensions=size){if(kind!=="gl")throw Error("Supported context: gl");return gl.createContext(ctx,dimensions);},
      get fillStyle(){return state.fillStyle;},set fillStyle(v){state.fillStyle=String(v);},
      get strokeStyle(){return state.strokeStyle;},set strokeStyle(v){state.strokeStyle=String(v);},
      get lineWidth(){return state.lineWidth;},set lineWidth(v){state.lineWidth=Number(v);},
      get fontSize(){return state.fontSize;},set fontSize(v){state.fontSize=Number(v);},
      save(){if(stack.length>=32)throw Error('Canvas save limit');stack.push({...state,matrix:[...state.matrix]});emit({op:'save'});},
      restore(){if(!stack.length)throw Error('Unbalanced canvas restore');state=stack.pop();emit({op:'restore'});},
      translate(x,y){const p=point(x,y);state.matrix[4]=p[0];state.matrix[5]=p[1];},
      scale(x,y=x){const m=state.matrix;m[0]*=x;m[1]*=x;m[2]*=y;m[3]*=y;},
      rotate(angle){const [a,b,c,d,e,f]=state.matrix,s=Math.sin(angle),k=Math.cos(angle);state.matrix=[a*k+c*s,b*k+d*s,c*k-a*s,d*k-b*s,e,f];},
      resetTransform(){state.matrix=[1,0,0,1,0,0];},
      beginPath(){path=[];current=[];},
      moveTo(x,y){current=[point(x,y)];path.push(current);},
      lineTo(x,y){if(!current.length)ctx.moveTo(x,y);else current.push(point(x,y));},
      closePath(){if(current.length)current.push([...current[0]]);},
      rect(x,y,w,h){ctx.moveTo(x,y);ctx.lineTo(x+w,y);ctx.lineTo(x+w,y+h);ctx.lineTo(x,y+h);ctx.closePath();},
      arc(x,y,r,start,end,anticlockwise=false){
        let sweep=end-start;
        if(!anticlockwise && sweep<0)sweep+=Math.PI*2;
        if(anticlockwise && sweep>0)sweep-=Math.PI*2;
        sweep=Math.max(-Math.PI*2,Math.min(Math.PI*2,sweep));
        const count=Math.max(2,Math.ceil(Math.abs(sweep)*12));
        for(let i=0;i<=count;i++){const a=start+sweep*i/count;ctx.lineTo(x+Math.cos(a)*r,y+Math.sin(a)*r);}
      },
      bezierCurveTo(x1,y1,x2,y2,x,y){
        if(!current.length)ctx.moveTo(0,0);
        const p0=current[current.length-1],p1=point(x1,y1),p2=point(x2,y2),p3=point(x,y);
        for(let i=1;i<=24;i++){const t=i/24,u=1-t;current.push([u*u*u*p0[0]+3*u*u*t*p1[0]+3*u*t*t*p2[0]+t*t*t*p3[0],u*u*u*p0[1]+3*u*u*t*p1[1]+3*u*t*t*p2[1]+t*t*t*p3[1]]);}
      },
      fill(){for(const points of path)if(points.length>2)emit({op:'path',points:points.map(p=>[...p]),fill:state.fillStyle});},
      stroke(){for(const points of path)if(points.length>1)emit({op:'path',points:points.map(p=>[...p]),stroke:state.strokeStyle,width:state.lineWidth});},
      fillRect(x,y,w,h){emit({op:'path',points:[point(x,y),point(x+w,y),point(x+w,y+h),point(x,y+h)],fill:state.fillStyle});},
      strokeRect(x,y,w,h){emit({op:'path',points:[point(x,y),point(x+w,y),point(x+w,y+h),point(x,y+h),point(x,y)],stroke:state.strokeStyle,width:state.lineWidth});},
      clipRect(x,y,w,h){emit({op:'clip',points:[point(x,y),point(x+w,y),point(x+w,y+h),point(x,y+h)]});},
      fillText(text,x,y){emit({op:'text',position:point(x,y),text:String(text),fill:state.fillStyle,fontSize:state.fontSize});},
      drawImage(source,x,y,w,h){emit({op:'image',source:typeof source==='string'?source:source.source,points:[point(x,y),point(x+w,y),point(x+w,y+h),point(x,y+h)]});},
    };
    return {ctx,commands};
  }
  return {
    paint(node){const size={width:node.canvasWidth??(typeof node.width==='number'?node.width:300),height:node.canvasHeight??(typeof node.height==='number'?node.height:160)};const {ctx,commands}=recorder(size);node.onPaint(ctx,size,node.props);return commands;},
    request(fn){if(typeof fn!=='function')throw Error('Frame callback required');if(frames.size>=64)throw Error('Frame queue limit');const id=next++;frames.set(id,fn);return id;},
    cancel(id){frames.delete(id);},get pending(){return frames.size;},
    tick(time){const batch=[...frames];frames.clear();for(const [,fn] of batch)fn(time);},
  };
})();
