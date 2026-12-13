import assert from 'node:assert/strict';
import {DirectoryMount, installDirectoryUI} from '../web/directory.mjs';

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
const originalWriter = file.createWritable;
file.createWritable = async () => { throw Error('Permission revoked'); };
call('write', '/failure.txt', 'keep this');
while (mount.flushing) await new Promise(resolve => setTimeout(resolve, 1));
assert.equal(mount.pending.size, 1);
assert.ok(reports.at(-1).error);
assert.equal(call('read', '/failure.txt').ok, 'keep this');
await assert.rejects(mount.connect(directory()), /pending saves/);
console.log('Directory adapter: async read/write/reload, UTF-8, path boundaries and failed-save retention pass.');

// A permanently locked file must not block independent writes.
assert.equal(call('write', '/other.txt', 'saved independently').ok, null);
while (mount.flushing) await new Promise(resolve => setTimeout(resolve, 1));
assert.deepEqual([...mount.pending.keys()], ['/failure.txt']);
await reloaded.connect(root);
assert.equal(reloaded.operation('read', '/other.txt'), 'saved independently');
assert.ok(reports.at(-1).error);
assert.match(reports.at(-1).text, /failure.txt/);

// A superseded in-flight write must not consume the newer value.
call('write', '/other.txt', 'first');
call('write', '/other.txt', 'latest');
while (mount.flushing) await new Promise(resolve => setTimeout(resolve, 1));
await reloaded.connect(root);
assert.equal(reloaded.operation('read', '/other.txt'), 'latest');

file.createWritable = originalWriter;
await mount.flush();
assert.equal(mount.pending.size, 0);
await reloaded.connect(root);
assert.equal(reloaded.operation('read', '/failure.txt'), 'keep this');

// A delayed automatic restore must respect the user's intervening choice.
const restoring = new DirectoryMount();
let cancelled = false;
const restoration = restoring.connect(root, () => cancelled);
cancelled = true;
await restoration;
assert.equal(restoring.root, null);
assert.equal(restoring.generation, 0);

// Simulate clicking browser-only while the remembered handle is awaiting permission.
const controls = {};
globalThis.document = {getElementById: id => controls[id] ??= {}};
globalThis.addEventListener = () => {};
let grant;
root.queryPermission = () => new Promise(resolve => { grant = resolve; });
globalThis.indexedDB = {
    open() {
        const request = {result: {
            close() {},
            transaction() {
                const tx = {objectStore: () => ({get: () => ({result: root})})};
                queueMicrotask(() => tx.oncomplete());
                return tx;
            },
        }};
        queueMicrotask(() => request.onsuccess());
        return request;
    },
};
const ui = installDirectoryUI({addEventListener() {}, focus() {}});
await new Promise(resolve => setImmediate(resolve));
ui.prompt();
controls['directory-fallback'].onclick();
grant('granted');
await new Promise(resolve => setImmediate(resolve));
assert.equal(ui.root, null);
assert.equal(ui.generation, 0);

// WAV payloads must survive a flush and reconnect without text transcoding.
const binary = Buffer.from([82, 73, 70, 70, 0, 255, 128, 13, 10]).toString('base64');
assert.equal(call('writeBytes', '/sound.wav', binary).ok, null);
while (mount.flushing) await new Promise(resolve => setTimeout(resolve, 1));
await reloaded.connect(root);
assert.equal(reloaded.operation('readBytes', '/sound.wav'), binary);
assert.ok(call('writeBytes', '/notes', binary).error);
