import { flushPromises, mount } from '@vue/test-utils';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { defineComponent } from 'vue';

import { readSystemTheme, type SystemTheme } from '@/bridge/commands';
import { onThemeChanged } from '@/bridge/events';
import { useSystemTheme } from '@/composables/useSystemTheme';

vi.mock('@/bridge/commands');
vi.mock('@/bridge/events');

const frost: SystemTheme = {
    accent: '#88c0d0',
    surfaces: {
        isDark: true,
        background: '#293141',
        text: '#e5e9f0',
        toolbar: '#242b3a',
        toolbarText: '#eceff4',
    },
};

const unlisten = vi.fn();
const root = document.documentElement;
const property = (name: string): string => root.style.getPropertyValue(name);

async function mountTheme(): Promise<{ unmount: () => void }> {
    const wrapper = mount(
        defineComponent({
            setup() {
                useSystemTheme();
            },
            template: '<div />',
        }),
    );
    await flushPromises();
    return wrapper;
}

beforeEach(() => {
    root.removeAttribute('style');
    delete root.dataset['theme'];
    vi.mocked(onThemeChanged).mockResolvedValue(unlisten);
    vi.mocked(readSystemTheme).mockResolvedValue({ success: true, data: frost });
});

describe('useSystemTheme', () => {
    it('hands CSS every colour Rust read', async () => {
        await mountTheme();
        expect(root.dataset['theme']).toBe('system');
        expect(property('--system-accent')).toBe('#88c0d0');
        expect(property('--system-scheme')).toBe('dark');
        expect(property('--system-bg')).toBe('#293141');
        expect(property('--system-text')).toBe('#e5e9f0');
        expect(property('--system-surface')).toBe('#242b3a');
        expect(property('--system-surface-text')).toBe('#eceff4');
    });

    it('follows a change, and leaves to CSS what the new theme does not name', async () => {
        await mountTheme();
        vi.mocked(onThemeChanged).mock.calls[0]?.[0]({ accent: '#a550a7', surfaces: null });
        expect(root.dataset['theme']).toBe('system');
        expect(property('--system-accent')).toBe('#a550a7');
        expect(property('--system-scheme')).toBe('');
        expect(property('--system-bg')).toBe('');
    });

    it.each([
        ['the desktop has no theme', { success: true, data: null }],
        ['the theme cannot be read', { success: false, error: 'INTERNAL' }],
    ] as const)("wears Petal's own palette when %s", async (_, result) => {
        vi.mocked(readSystemTheme).mockResolvedValue(result);
        await mountTheme();
        expect(root.dataset['theme']).toBe('default');
        expect(property('--system-bg')).toBe('');
    });

    it('stops listening when it unmounts', async () => {
        const wrapper = await mountTheme();
        wrapper.unmount();
        expect(unlisten).toHaveBeenCalledOnce();
    });
});
