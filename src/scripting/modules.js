// Synchronous CommonJS-style modules over local VFS documents; not Node.js.
const require = (() => {
  const cache=new Map();
  const pending=new Map();
  let total=0;
  const settings=Object.freeze({
    get executableKey(){return JSON.parse(__settings("identity","key","null"));},
    getOS:key=>JSON.parse(__settings('os',String(key),'null')),
    get:(key,fallback=null)=>{const value=JSON.parse(__settings('get',String(key),'null'));return value===null?fallback:value;},
    set:(key,value)=>JSON.parse(__settings('set',String(key),JSON.stringify(value))),
    delete:key=>JSON.parse(__settings('delete',String(key),'null')),
  });
  function builtin(name){if(name==='irix:settings')return settings;if(name==='irix:gl')return gl;}
  function importer(directory) {
    const load = function require(specifier) {
      const built=builtin(specifier);if(built)return built;
      let file=JSON.parse(__readModule(String(specifier),directory,false));
      if(cache.has(file.filename)) return cache.get(file.filename).exports;
      file=JSON.parse(__readModule(String(specifier),directory,true));
      if(cache.size>=64 || total+file.bytes>8_000_000) throw new Error('TypeScript module budget exceeded (64 modules / 8 MB)');
      const module={exports:{}};
      cache.set(file.filename,module); total+=file.bytes;
      try {
        const execute=new Function('module','exports','require','__filename','__dirname', '"use strict";\n'+file.source);
        execute(module,module.exports,importer(file.directory),file.filename,file.directory);
        return module.exports;
      } catch(error) {
        cache.delete(file.filename); total-=file.bytes;
        throw new Error(`Module ${file.filename}: ${String(error)}`);
      }
    };
    load.async = specifier => {
      const built=builtin(specifier);if(built)return Promise.resolve(built);
      let file;
      try {file=JSON.parse(__readModule(String(specifier),directory,false));}
      catch(error){return Promise.reject(error);}
      if(cache.has(file.filename)) return Promise.resolve(cache.get(file.filename).exports);
      if(pending.has(file.filename)) return pending.get(file.filename);
      const task=resources.readText(file.filename).then(source=>{
        if(cache.has(file.filename))return cache.get(file.filename).exports;
        const budget=source.length*3;
        if(cache.size>=64 || total+budget>8_000_000)throw new Error('TypeScript module budget exceeded');
        const module={exports:{}};cache.set(file.filename,module);total+=budget;
        try {
          const execute=new Function('module','exports','require','__filename','__dirname','"use strict";\n'+__compileTypeScript(source,file.filename));
          execute(module,module.exports,importer(file.directory),file.filename,file.directory);
          return module.exports;
        } catch(error){cache.delete(file.filename);total-=budget;throw error;}
      }).finally(()=>pending.delete(file.filename));
      pending.set(file.filename,task);return task;
    };
    return load;
  }
  return importer(undefined);
})();
