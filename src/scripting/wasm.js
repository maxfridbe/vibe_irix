// Synchronous standalone WASM bridge; not a browser WebAssembly polyfill.
const __wasm = (() => {
  function request(op, fields) { return JSON.parse(__wasmRequest(JSON.stringify({op,...fields}))); }
  function load(source) {
    if (typeof source !== 'string') source = Array.from(source);
    const info = request('load', {source});
    const id = info.id;
    const exports = Object.create(null);
    for (const [name, signature] of Object.entries(info.exports)) {
      exports[name] = (...args) => {
        const encoded = args.map((v,i) => {
          if(signature.params[i] !== 'I64') return v;
          if(typeof v !== 'bigint') throw new Error('Use BigInt for i64 arguments');
          return String(v);
        });
        const result = request('call', {id, name, args:encoded}).map((v,i) => signature.results[i] === 'I64' ? BigInt(v) : v);
        return result.length === 0 ? undefined : result.length === 1 ? result[0] : result;
      };
    }
    return Object.freeze({exports:Object.freeze(exports),
      memory:Object.freeze({
        read:(offset,length) => new Uint8Array(request('read',{id,offset,length})),
        write:(offset,bytes) => request('write',{id,offset,bytes:Array.from(bytes)}),
        readString:offset => request('readString',{id,offset}),
        writeString:(offset,text) => request('writeString',{id,offset,text:String(text)}),
        grow:pages => request('grow',{id,pages})
      }), close:() => request('close',{id})
    });
  }
  return Object.freeze({load, loadAsync:(source,options={})=>typeof source==='string' ? resources.readBytes(source,options).then(bytes=>load(bytes)) : Promise.resolve().then(()=>load(source))});
})();
