// Portable early OpenGL-style immediate-mode subset, recorded into canvas meshes.
const gl=(()=>{
  const C={POINTS:0,LINES:1,LINE_LOOP:2,LINE_STRIP:3,TRIANGLES:4,TRIANGLE_STRIP:5,TRIANGLE_FAN:6,QUADS:7,MODELVIEW:5888,PROJECTION:5889,COLOR_BUFFER_BIT:16384};
  const identity=()=>[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1];
  const multiply=(a,b)=>Array.from({length:16},(_,i)=>{const r=i%4,c=Math.floor(i/4);return a[r]*b[c*4]+a[r+4]*b[c*4+1]+a[r+8]*b[c*4+2]+a[r+12]*b[c*4+3];});
  const transform=(m,p)=>[0,1,2,3].map(r=>m[r]*p[0]+m[r+4]*p[1]+m[r+8]*p[2]+m[r+12]*p[3]);
  function finite(...v){if(v.some(n=>typeof n!=='number'||!Number.isFinite(n)||Math.abs(n)>1e6))throw Error('Invalid GL number');}
  const rgba=v=>v.map(n=>Math.round(Math.max(0,Math.min(1,n))*255));
  const hex=v=>'#'+rgba(v).map(n=>n.toString(16).padStart(2,'0')).join('');
  function createContext(canvas,size){
    finite(size.width,size.height);if(size.width<=0||size.height<=0)throw Error('Invalid GL canvas size');
    let mode=C.MODELVIEW,primitive=null,vertices=[],color=[1,1,1,1],clear=[0,0,0,1],width=1,count=0;
    const matrices=new Map([[C.MODELVIEW,[identity()]],[C.PROJECTION,[identity()]]]);
    let viewport=[0,0,size.width,size.height],combined=null;
    const outside=()=>{if(primitive!==null)throw Error('GL operation inside begin/end');};
    const stack=()=>matrices.get(mode);
    const mult=m=>{outside();finite(...m);const s=stack();s[s.length-1]=multiply(s[s.length-1],m);combined=null;};
    const mix=(a,b,t)=>({p:a.p.map((v,j)=>v+(b.p[j]-v)*t),c:a.c.map((v,j)=>v+(b.c[j]-v)*t)});
    const inside=v=>v.p[3]>0 && Math.abs(v.p[0])<=v.p[3] && Math.abs(v.p[1])<=v.p[3] && Math.abs(v.p[2])<=v.p[3];
    function clip(poly){
      // Most workstation geometry is fully in view; avoid six clipping allocations.
      if(poly.every(inside))return poly;
      for(let axis=0;axis<3;axis++)for(const sign of [-1,1]){
        const output=[];
        for(let i=0;i<poly.length;i++){
          const a=poly[i],b=poly[(i+1)%poly.length],da=a.p[3]+sign*a.p[axis],db=b.p[3]+sign*b.p[axis];
          if(da>=0)output.push(a);
          if((da>=0)!==(db>=0))output.push(mix(a,b,da/(da-db)));
        }
        poly=output;
      }
      return poly;
    }
    function project(v){const w=v.p[3];if(Math.abs(w)<1e-9)return null;return {p:[viewport[0]+(v.p[0]/w+1)*viewport[2]/2,size.height-viewport[1]-(v.p[1]/w+1)*viewport[3]/2],c:v.c};}
    function triangle(a,b,c){const p=clip([a,b,c]).map(project);if(p.some(v=>!v))return;for(let i=1;i+1<p.length;i++)canvas.mesh([p[0].p,p[i].p,p[i+1].p],[rgba(p[0].c),rgba(p[i].c),rgba(p[i+1].c)]);}
    function line(a,b){
      for(let axis=0;axis<3;axis++)for(const sign of [-1,1]){
        const da=a.p[3]+sign*a.p[axis],db=b.p[3]+sign*b.p[axis];if(da<0&&db<0)return;
        if((da>=0)!==(db>=0)){const v=mix(a,b,da/(da-db));if(da<0)a=v;else b=v;}
      }
      const p=project(a),q=project(b);if(!p||!q)return;
      canvas.glLine([p.p,q.p],hex(p.c),width);
    }
    const api={...C,
      matrixMode(value){outside();if(!matrices.has(value))throw Error('Unsupported matrix mode');mode=value;},
      loadIdentity(){outside();const s=stack();s[s.length-1]=identity();combined=null;},
      multMatrixf(m){if(m.length!==16)throw Error('GL matrix needs 16 values');mult(Array.from(m));},
      pushMatrix(){outside();if(stack().length>=32)throw Error('GL matrix stack limit');stack().push([...stack().at(-1)]);},
      popMatrix(){outside();if(stack().length===1)throw Error('GL matrix stack underflow');stack().pop();combined=null;},
      translatef(x,y,z){finite(x,y,z);const m=identity();m[12]=x;m[13]=y;m[14]=z;mult(m);},
      scalef(x,y,z){finite(x,y,z);const m=identity();m[0]=x;m[5]=y;m[10]=z;mult(m);},
      rotatef(degrees,x,y,z){finite(degrees,x,y,z);const n=Math.hypot(x,y,z);if(!n)throw Error('GL rotation axis is zero');x/=n;y/=n;z/=n;const a=degrees*Math.PI/180,c=Math.cos(a),s=Math.sin(a),t=1-c;mult([t*x*x+c,t*x*y+s*z,t*x*z-s*y,0,t*x*y-s*z,t*y*y+c,t*y*z+s*x,0,t*x*z+s*y,t*y*z-s*x,t*z*z+c,0,0,0,0,1]);},
      ortho(l,r,b,t,n,f){finite(l,r,b,t,n,f);if(l===r||b===t||n===f)throw Error('Invalid orthographic volume');mult([2/(r-l),0,0,0,0,2/(t-b),0,0,0,0,-2/(f-n),0,-(r+l)/(r-l),-(t+b)/(t-b),-(f+n)/(f-n),1]);},
      frustum(l,r,b,t,n,f){finite(l,r,b,t,n,f);if(l===r||b===t||n<=0||f<=n)throw Error('Invalid perspective volume');mult([2*n/(r-l),0,0,0,0,2*n/(t-b),0,0,(r+l)/(r-l),(t+b)/(t-b),-(f+n)/(f-n),-1,0,0,-2*f*n/(f-n),0]);},
      viewport(x,y,w,h){outside();finite(x,y,w,h);if(w<0||h<0)throw Error('Invalid viewport');viewport=[x,y,w,h];},
      color3f(r,g,b){api.color4f(r,g,b,1);},color4f(r,g,b,a){finite(r,g,b,a);color=[r,g,b,a];},
      clearColor(r,g,b,a){outside();finite(r,g,b,a);clear=[r,g,b,a];},
      clear(mask){outside();if(mask!==C.COLOR_BUFFER_BIT)throw Error('Only COLOR_BUFFER_BIT is supported');canvas.save();canvas.resetTransform();canvas.fillStyle=hex(clear);canvas.fillRect(0,0,size.width,size.height);canvas.restore();},
      lineWidth(w){outside();finite(w);if(w<=0||w>1000)throw Error('Invalid line width');width=w;},
      begin(value){outside();if(![0,1,2,3,4,5,6,7].includes(value))throw Error('Unsupported GL primitive');primitive=value;vertices=[];},
      vertex2f(x,y){api.vertex3f(x,y,0);},
      vertex3f(x,y,z){if(primitive===null)throw Error('vertex requires begin');finite(x,y,z);if(++count>4096)throw Error('GL vertex limit');combined??=multiply(matrices.get(C.PROJECTION).at(-1),matrices.get(C.MODELVIEW).at(-1));vertices.push({p:transform(combined,[x,y,z,1]),c:[...color]});},
      end(){
        if(primitive===null)throw Error('end requires begin');const p=primitive,v=vertices;primitive=null;
        if(p===C.TRIANGLES)for(let i=0;i+2<v.length;i+=3)triangle(v[i],v[i+1],v[i+2]);
        if(p===C.QUADS)for(let i=0;i+3<v.length;i+=4){triangle(v[i],v[i+1],v[i+2]);triangle(v[i],v[i+2],v[i+3]);}
        if(p===C.TRIANGLE_FAN)for(let i=1;i+1<v.length;i++)triangle(v[0],v[i],v[i+1]);
        if(p===C.TRIANGLE_STRIP)for(let i=0;i+2<v.length;i++)triangle(v[i+(i%2)],v[i+1-(i%2)],v[i+2]);
        if(p===C.LINES)for(let i=0;i+1<v.length;i+=2)line(v[i],v[i+1]);
        if(p===C.LINE_STRIP||p===C.LINE_LOOP){for(let i=0;i+1<v.length;i++)line(v[i],v[i+1]);if(p===C.LINE_LOOP&&v.length>1)line(v.at(-1),v[0]);}
        if(p===C.POINTS)for(const vtx of v){if([0,1,2].some(i=>Math.abs(vtx.p[i])>vtx.p[3]))continue;const q=project(vtx);if(q){canvas.save();canvas.fillStyle=hex(q.c);canvas.fillRect(q.p[0]-.5,q.p[1]-.5,1,1);canvas.restore();}}
      },
    };
    return Object.freeze(api);
  }
  return Object.freeze({...C,createContext});
})();
