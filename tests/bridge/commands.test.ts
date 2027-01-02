import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, describe, expect, it } from 'vitest';

import { readSystemTheme, takePendingFiles, type SystemTheme } from '@/bridge/commands';

/** What `invoke` rejects with when a command fails: its `Error` serialised, a bare code string. */
async function rejectWith(code: string): Promise<never> {
    // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- copies Tauri, which rejects with the string
    return await Promise.reject(code);
}

afterEach(() => {
    clearMocks();
});

describe('takePendingFiles', () => {
    it('calls the command by its Rust name and returns its files', async () => {
        const calls: string[] = [];
        mockIPC((cmd) => {
            calls.push(cmd);
            return ['/notes/todo.txt'];
        });
        expect(await takePendingFiles()).toEqual({ success: true, data: ['/notes/todo.txt'] });
        expect(calls).toEqual(['take_pending_files']);
    });

    it('returns the code the command rejected with', async () => {
        // Not INTERNAL, the one code this command sends today: that is also the fallback, so it
        // would pass even if the bridge dropped the code.
        mockIPC(() => rejectWith('FILE_READ_FAILED'));
        expect(await takePendingFiles()).toEqual({ success: false, error: 'FILE_READ_FAILED' });
    });
});

describe('readSystemTheme', () => {
    it('calls the command by its Rust name and returns the theme', async () => {
        const theme: SystemTheme = { accent: '#88c0d0', surfaces: null };
        const calls: string[] = [];
        mockIPC((cmd) => {
            calls.push(cmd);
            return theme;
        });
        expect(await readSystemTheme()).toEqual({ success: true, data: theme });
        expect(calls).toEqual(['read_system_theme']);
    });

    it('returns the code the command rejected with', async () => {
        mockIPC(() => rejectWith('FILE_READ_FAILED'));
        expect(await readSystemTheme()).toEqual({ success: false, error: 'FILE_READ_FAILED' });
    });
});
