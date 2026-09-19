import assert from 'node:assert/strict';
import {DirectoryMount} from '../web/directory.mjs';

function directory(name = 'vibeirix') {
    const entries = new Map();
    const root = {
        name, kind: 'directory', entries: async function* () { yield* entries; },
        getDirectoryHandle: async (name, options) => {
            if (!entries.has(name) && options?.create) entries.set(name, directory(name));
            const entry = entries.get(name);
            if (entry?.kind !== 'directory') throw Error('Not a directory');
            return entry;
        },
        getFileHandle: async (name, options) => {
            if (!entries.has(name) && options?.create) {
                let bytes = new Uint8Array();
                entries.set(name, {kind: 'file', getFile: async () => ({size: bytes.length, arrayBuffer: async () => bytes.buffer}),
                    createWritable: async () => ({write: async data => { bytes = data; }, close: async () => {}, abort: async () => {}})});
            }
            if (entries.get(name)?.kind !== 'file') throw Error('Not a file');
            return entries.get(name);
        },
    };
    return root;
}
const root = directory();
const reports = [];
const mount = new DirectoryMount((text, error) => reports.push({text, error}));
await mount.connect(root);
const call = (op, path, text) => JSON.parse(mount.request(op, path, text));
assert.deepEqual(call('list', '/').ok, []);
assert.equal(call('mkdir', '/notes').ok, null);
assert.equal(call('write', '/notes/a.ts', 'let café = 1;').ok, null);
while (mount.flushing) await new Promise(resolve => setTimeout(resolve, 1));
assert.equal(mount.pending.size, 0);
const reloaded = new DirectoryMount();
await reloaded.connect(root);
assert.equal(JSON.parse(reloaded.request('read', '/notes/a.ts')).ok, 'let café = 1;');
assert.equal(Buffer.from(JSON.parse(reloaded.request('readBytes', '/notes/a.ts')).ok, 'base64').toString(), 'let café = 1;');
assert.ok(call('write', '/../escape', 'no').error);
assert.ok(call('write', '/notes', 'no').error);
assert.ok(call('mkdir', '/notes').error);
const file = await root.getFileHandle('failure.txt', {create: true});
file.createWritable = async () => { throw Error('Permission revoked'); };
call('write', '/failure.txt', 'keep this');
while (mount.flushing) await new Promise(resolve => setTimeout(resolve, 1));
assert.equal(mount.pending.size, 1);
assert.ok(reports.at(-1).error);
assert.equal(call('read', '/failure.txt').ok, 'keep this');
await assert.rejects(mount.connect(directory()), /pending saves/);
console.log('Directory adapter: async read/write/reload, UTF-8, path boundaries and failed-save retention pass.');
