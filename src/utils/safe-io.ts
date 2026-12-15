/**
 * Safe file I/O and HTML escaping helpers.
 * @module utils/safe-io
 */

import * as fs from 'fs';

/**
 * Atomically write a UTF-8 file by writing to a sibling temp file and renaming into place.
 * Prevents partial/corrupted files on crash or concurrent readers.
 */
export function writeAtomicFileSync(targetPath: string, content: string, mode?: number): void {
    const tmpPath = `${targetPath}.${process.pid}.${Date.now()}.${Math.random().toString(36).slice(2, 8)}.tmp`;
    try {
        fs.writeFileSync(tmpPath, content, mode !== undefined ? { encoding: 'utf-8', mode } : 'utf-8');
        if (mode !== undefined) {
            try {
                fs.chmodSync(tmpPath, mode);
            } catch {
                // Best-effort on platforms that ignore POSIX modes (e.g. Windows)
            }
        }
        fs.renameSync(tmpPath, targetPath);
    } catch (err) {
        try {
            fs.unlinkSync(tmpPath);
        } catch {
            // Ignore cleanup failure
        }
        throw err;
    }
}

/**
 * Escape untrusted text before inserting into HTML webviews.
 */
export function escapeHtml(text: unknown): string {
    return String(text ?? '').replace(/[&<>"']/g, (ch) => {
        switch (ch) {
            case '&': return '&amp;';
            case '<': return '&lt;';
            case '>': return '&gt;';
            case '"': return '&quot;';
            case "'": return '&#39;';
            default: return ch;
        }
    });
}
