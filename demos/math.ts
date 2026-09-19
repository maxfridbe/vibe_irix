// A normal TypeScript module wrapping a standalone WASM binary, relative to this file.
const wasm = irix.wasm.load(__dirname + '/math.wasm');
module.exports = {
  add(a: number,b: number) { return wasm.exports.add(a,b); },
  echo(text: string) {
    text=String(text);
    if(text.length>63) throw new Error('Use at most 63 characters for the 256-byte scratch buffer');
    const pointer=wasm.exports.buffer();
    wasm.memory.writeString(pointer,text);  // UTF-8, including trailing zero
    return wasm.memory.readString(pointer);
  },
  close() { wasm.close(); }
};
