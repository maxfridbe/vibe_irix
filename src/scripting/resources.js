// Native client fetch subset. All I/O settles promises on the owning JS worker.
class AbortSignal {
  constructor(){this.aborted=false;this.listeners=new Set();}
  addEventListener(type,fn){if(type==='abort')this.listeners.add(fn);}
  removeEventListener(type,fn){if(type==='abort')this.listeners.delete(fn);}
  throwIfAborted(){if(this.aborted)throw new Error('AbortError');}
}
class AbortController {
  constructor(){this.signal=new AbortSignal();}
  abort(){if(this.signal.aborted)return;this.signal.aborted=true;for(const fn of this.signal.listeners)fn();this.signal.listeners.clear();}
}
class Headers {
  constructor(init={}) {
    this.values=new Map();
    const pairs=init instanceof Headers ? init.entries() : Array.isArray(init) ? init : Object.entries(init);
    for(const [key,value] of pairs)this.set(key,value);
  }
  get(key){return this.values.get(String(key).toLowerCase())??null;}
  has(key){return this.values.has(String(key).toLowerCase());}
  set(key,value){this.values.set(String(key).toLowerCase(),String(value));}
  entries(){return this.values.entries();}
  [Symbol.iterator](){return this.entries();}
  forEach(fn){for(const [key,value] of this.values)fn(value,key,this);}
}
const __resources=(()=>{
  const pending=new Map();
  function start(options,signal,transform=value=>value) {
    return new Promise((resolve,reject)=>{
      if(signal?.aborted){reject(new Error('AbortError'));return;}
      const id=__resourceStart(JSON.stringify(options));
      const abort=()=>{__resourceCancel(id);pending.delete(id);reject(new Error('AbortError'));};
      signal?.addEventListener('abort',abort);
      pending.set(id,{resolve,reject,transform,cleanup:()=>signal?.removeEventListener('abort',abort)});
    });
  }
  function dispatch(results){
    for(const result of results){
      const task=pending.get(result.id);if(!task)continue;
      pending.delete(result.id);task.cleanup();
      if(!result.ok){task.reject(new Error(result.error));continue;}
      try{task.resolve(task.transform(result.value));}catch(error){task.reject(error);}
    }
  }
  return Object.freeze({start,dispatch});
})();
function fetch(url,options={}) {
  return __resources.start({kind:'fetch',url:String(url),method:options.method??'GET',
    headers:Object.fromEntries(new Headers(options.headers)),body:options.body instanceof ArrayBuffer ? Array.from(new Uint8Array(options.body)) : ArrayBuffer.isView(options.body) ? Array.from(new Uint8Array(options.body.buffer,options.body.byteOffset,options.body.byteLength)) : options.body??null},
    options.signal,result=>{
      let used=false;
      const take=fn=>Promise.resolve().then(()=>{if(used)throw new Error('Response body already consumed');used=true;return fn();});
      return Object.freeze({url:result.url,status:result.status,statusText:'',ok:result.status>=200&&result.status<300,
        headers:new Headers(result.headers),get bodyUsed(){return used;},
        text:()=>take(()=>result.text),json:()=>take(()=>JSON.parse(result.text)),
        bytes:()=>take(()=>new Uint8Array(result.body)),arrayBuffer:()=>take(()=>new Uint8Array(result.body).buffer)});
    });
}
const resources=Object.freeze({
  readText:(url,options={})=>__resources.start({kind:'text',url:String(url)},options.signal),
  readBytes:(url,options={})=>__resources.start({kind:'bytes',url:String(url)},options.signal,value=>new Uint8Array(value)),
  loadImage:(url,options={})=>__resources.start({kind:'image',url:String(url)},options.signal),
});
