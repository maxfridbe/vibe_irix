// Real SQLite calls into the bundled WASM instance. Each database owns its module.
module.exports = Object.freeze({open(source=__dirname + '/sqlite.wasm') {
  const wasm = irix.wasm.load(source);
  try { return openDatabase(wasm); } catch(error) {wasm.close();throw error;}
}});
function openDatabase(wasm) {
  const c = wasm.exports, memory = wasm.memory;
  if (c._initialize) c._initialize();
  let db = 0, closed = false;
  function alloc(size) {const ptr=c.malloc(size);if(!ptr)throw new Error('SQLite WASM out of memory');return ptr;}
  function string(text) {
    const p=alloc(String(text).length*4+1);
    try {memory.writeString(p,String(text));return p;} catch(e){c.free(p);throw e;}
  }
  function pointer(address) {const b=memory.read(address,4);return (b[0]|b[1]<<8|b[2]<<16|b[3]<<24)>>>0;}
  function check(code) {if(code!==0)throw new Error(memory.readString(c.sqlite3_errmsg(db)));}
  const out=alloc(4), name=string(':memory:');
  try {const code=c.sqlite3_open(name,out);db=pointer(out);check(code);}
  finally {c.free(name);c.free(out);}
  return Object.freeze({
    version:memory.readString(c.sqlite3_libversion()),
    query(sql, params=[]) {
      if(closed)throw new Error('Database is closed');
      if(typeof sql!=='string'||sql.includes('\0'))throw new Error('SQL must be a string without NUL');
      let text=0, output=0, tail=0, statement=0;
      try {
        text=string(sql);output=alloc(4);tail=alloc(4);
        check(c.sqlite3_prepare_v2(db,text,-1,output,tail));statement=pointer(output);
        if(memory.readString(pointer(tail)).trim())throw new Error('Use one SQL statement per query');
        if(!statement)return {columns:[],rows:[],changes:0};
        for(let i=0;i<params.length;i++) {
          const v=params[i];
          if(v===null)check(c.sqlite3_bind_null(statement,i+1));
          else if(typeof v==='number'&&Number.isFinite(v))check(c.sqlite3_bind_double(statement,i+1,v));
          else if(typeof v==='string') {if(v.includes('\0'))throw new Error('Text parameters cannot contain NUL');const p=string(v);try{check(c.sqlite3_bind_text(statement,i+1,p,-1,-1));}finally{c.free(p);}}
          else throw new Error('SQL parameters must be strings, finite numbers or null');
        }
        const count=c.sqlite3_column_count(statement), columns=[];
        for(let i=0;i<count;i++)columns.push(memory.readString(c.sqlite3_column_name(statement,i)));
        const rows=[]; let code;
        while((code=c.sqlite3_step(statement))===100) {
          if(rows.length>=1000)throw new Error('Query exceeds 1000 rows; add LIMIT');
          const row=[];
          for(let i=0;i<count;i++) {
            const type=c.sqlite3_column_type(statement,i);
            row.push(type===5?null:type===1||type===2?c.sqlite3_column_double(statement,i):type===4?Array.from(memory.read(c.sqlite3_column_blob(statement,i),c.sqlite3_column_bytes(statement,i))):memory.readString(c.sqlite3_column_text(statement,i)));
          }
          rows.push(row);
        }
        if(code!==101)check(code);
        return {columns,rows,changes:c.sqlite3_changes(db)};
      } finally {if(statement)c.sqlite3_finalize(statement);c.free(text);c.free(output);c.free(tail);}
    },
    close() {if(!closed){c.sqlite3_close(db);wasm.close();closed=true;}}
  });
}
