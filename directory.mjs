// Permission-scoped async filesystem; Rust renders from a hydrated byte cache.
// No built-in VFS files are copied here. Writes are serialized and failures visible.
export class DirectoryMount {
    constructor(report = () => {}) {
        this.report = report;
        this.root = null;
        this.files = new Map();
        this.pending = new Map();
        this.flushing = false;
        this.generation = 0;
    }
    async connect(root) {
        if (this.pending.size) throw Error('Finish pending saves before changing folders.');
        const files = new Map([['/', null]]);
        let bytes = 0;
        async function walk(directory, prefix, depth) {
            if (depth > 12) throw Error('Folder nesting exceeds 12 levels. Choose a smaller folder.');
            for await (const [name, entry] of directory.entries()) {
                const path = `${prefix}/${name}`;
                if (files.size >= 4096) throw Error('Folder exceeds 4096 entries. Choose a smaller folder.');
                if (entry.kind === 'directory') {
                    files.set(path, null);
                    await walk(entry, path, depth + 1);
                } else {
                    const file = await entry.getFile();
                    bytes += file.size;
                    if (bytes > 64 * 1024 * 1024) throw Error('Folder exceeds 64 MiB. Choose a smaller folder.');
                    files.set(path, new Uint8Array(await file.arrayBuffer()));
                }
            }
        }
        await walk(root, '', 0);
        this.root = root;
        this.files = files;
        this.generation++;
        this.report(`Connected ${root.name} at /mnt/web`, false);
    }
    request(op, path, text) {
        if (!this.root) return undefined;
        try { return JSON.stringify({ok: this.operation(op, path, text)}); }
        catch (error) { return JSON.stringify({error: String(error.message || error)}); }
    }
    operation(op, path, text) {
        if (path !== '/' && (!path.startsWith('/') || path.split('/').slice(1).some(p => !p || p === '.' || p === '..' || p.includes('\\')))) throw Error('Invalid mount path');
        const exists = this.files.has(path), entry = this.files.get(path);
        const parent = path.slice(0, path.lastIndexOf('/')) || '/';
        if (op === 'list') {
            if (!exists || entry !== null) throw Error('Not a directory');
            return [...this.files].filter(([p]) => p !== path && (p.slice(0, p.lastIndexOf('/')) || '/') === path).map(([p, value]) => [p, value === null]);
        }
        if (['read', 'readBytes', 'stat'].includes(op)) {
            if (!exists) throw Error('No such file');
            if (op === 'stat') return {bytes: entry?.length || 0, modified: null};
            if (entry === null) throw Error('Is a directory');
            if (op === 'read') return new TextDecoder('utf-8', {fatal: true}).decode(entry);
            let binary = '';
            for (let i = 0; i < entry.length; i += 8192) binary += String.fromCharCode(...entry.subarray(i, i + 8192));
            return btoa(binary);
        }
        if (op !== 'write' && op !== 'mkdir') throw Error('Unsupported directory operation');
        if (path === '/' || this.files.get(parent) !== null) throw Error('Parent directory does not exist');
        if (op === 'mkdir' && exists) throw Error('File already exists');
        if (op === 'write' && exists && entry === null) throw Error('Is a directory');
        const data = op === 'mkdir' ? null : new TextEncoder().encode(text ?? '');
        this.files.set(path, data);
        this.pending.set(path, data);
        void this.flush();
        return null;
    }
    async flush() {
        if (this.flushing) return;
        this.flushing = true;
        try {
            while (this.pending.size) {
                const [path, data] = this.pending.entries().next().value;
                const parts = path.slice(1).split('/'), name = parts.pop();
                let directory = this.root;
                for (const part of parts) directory = await directory.getDirectoryHandle(part);
                if (data === null) await directory.getDirectoryHandle(name, {create: true});
                else {
                    const file = await directory.getFileHandle(name, {create: true});
                    const writer = await file.createWritable();
                    try { await writer.write(data); await writer.close(); }
                    catch (error) { await writer.abort().catch(() => {}); throw error; }
                }
                if (this.pending.get(path) === data) this.pending.delete(path);
            }
            this.report('Folder saves complete', false);
        } catch (error) {
            this.report(`File not saved to disk: ${error.message || error}. Keep this tab open and retry.`, true);
        } finally { this.flushing = false; }
    }
}

export function installDirectoryUI(canvas) {
    const panel = document.getElementById('directory-panel');
    const message = document.getElementById('directory-message');
    const connect = document.getElementById('directory-connect');
    const fallback = document.getElementById('directory-fallback');
    const retry = document.getElementById('directory-retry');
    const banner = document.getElementById('directory-error');
    const mount = new DirectoryMount((text, error) => {
        banner.hidden = !error;
        document.getElementById('directory-error-text').textContent = text;
    });
    let prompted = false, loading = false;
    mount.prompt = () => {
        prompted = true;
        panel.hidden = false;
        message.textContent = typeof showDirectoryPicker === 'function'
            ? 'Choose a folder. Vibe IRIX uses a vibeirix subdirectory for documents and .Xdefaults settings. Nothing from the built-in desktop is copied.'
            : 'This browser cannot connect a writable folder. Browser-only storage is available for this site.';
        connect.disabled = typeof showDirectoryPicker !== 'function';
        fallback.textContent = mount.root ? 'Keep current folder' : 'Use browser-only storage';
    };
    globalThis.vibeIrixDirectory = mount;
    for (const type of ['pointerdown', 'keydown']) canvas.addEventListener(type, event => {
        if (!prompted && !mount.root) {
            event.preventDefault(); event.stopImmediatePropagation(); mount.prompt();
        }
    }, true);
    fallback.onclick = () => { if (!loading) { panel.hidden = true; canvas.focus(); } };
    connect.onclick = async () => {
        // Must call the picker directly from a user gesture, before awaiting anything.
        const selection = showDirectoryPicker({id: 'vibeirix', mode: 'readwrite'});
        loading = true; connect.disabled = true; fallback.disabled = true;
        try {
            const selected = await selection;
            const root = selected.name.toLowerCase() === 'vibeirix' ? selected : await selected.getDirectoryHandle('vibeirix', {create: true});
            message.textContent = 'Reading the Vibe IRIX folder…';
            await mount.connect(root);
            await remember(root).catch(() => {});
            panel.hidden = true; canvas.focus();
        } catch (error) {
            message.textContent = error.name === 'AbortError' ? 'No folder selected. Choose a folder or use browser-only storage.' : `Could not connect: ${error.message || error}`;
        } finally { loading = false; connect.disabled = false; fallback.disabled = false; }
    };
    retry.onclick = () => { void mount.flush(); };
    addEventListener('beforeunload', event => { if (mount.pending.size) { event.preventDefault(); event.returnValue = ''; } });
    // Restore only already-granted access. New permission always requires a gesture.
    void remember().then(async root => {
        if (root && !prompted && await root.queryPermission({mode: 'readwrite'}) === 'granted') {
            await mount.connect(root);
        }
    }).catch(() => {});
    return mount;
}
function remember(value) {
    return new Promise((resolve, reject) => {
        const open = indexedDB.open('vibeirix-directory', 1);
        open.onupgradeneeded = () => open.result.createObjectStore('handles');
        open.onerror = () => reject(open.error);
        open.onsuccess = () => {
            const db = open.result, tx = db.transaction('handles', value ? 'readwrite' : 'readonly');
            const request = value ? tx.objectStore('handles').put(value, 'root') : tx.objectStore('handles').get('root');
            tx.oncomplete = () => { db.close(); resolve(request.result); };
            tx.onerror = () => { db.close(); reject(tx.error); };
        };
    });
}
