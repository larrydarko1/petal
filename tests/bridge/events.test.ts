import { emit } from '@tauri-apps/api/event';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, describe, expect, it } from 'vitest';

import { onFileOpened, onThemeChanged } from '@/bridge/events';

afterEach(() => {
    clearMocks();
});

describe('onFileOpened', () => {
    it('hands the handler the path Rust emitted on file:opened', async () => {
        mockIPC(() => null, { shouldMockEvents: true });
        const paths: string[] = [];
        const unlisten = await onFileOpened((path) => paths.push(path));
        await emit('file:opened', '/notes/todo.txt');
        unlisten();
        await emit('file:opened', '/notes/ignored.txt');
        expect(paths).toEqual(['/notes/todo.txt']);
    });
});

describe('onThemeChanged', () => {
    it('hands the handler the theme Rust emitted on theme:changed', async () => {
        mockIPC(() => null, { shouldMockEvents: true });
        const themes: unknown[] = [];
        const unlisten = await onThemeChanged((theme) => themes.push(theme));
        await emit('theme:changed', { accent: '#88c0d0', surfaces: null });
        await emit('theme:changed', null);
        unlisten();
        expect(themes).toEqual([{ accent: '#88c0d0', surfaces: null }, null]);
    });
});
