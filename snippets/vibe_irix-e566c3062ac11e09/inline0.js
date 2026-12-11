
export function directoryRequest(op, path, text) {
    return globalThis.vibeIrixDirectory?.request(op, path, text) ?? undefined;
}
export function directoryGeneration() { return globalThis.vibeIrixDirectory?.generation ?? 0; }
export function directoryPrompt() { globalThis.vibeIrixDirectory?.prompt(); }
