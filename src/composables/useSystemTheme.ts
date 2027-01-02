// Dresses the page in the desktop's colours, and again each time they change. Owns `data-theme` and
// the `--system-*` properties on <html>; _theme.scss turns those into the palette.
import { onMounted, onUnmounted } from 'vue';

import { readSystemTheme, type SystemTheme } from '@/bridge/commands';
import { onThemeChanged, type Unlisten } from '@/bridge/events';

export function useSystemTheme(): void {
    let unlisten: Unlisten | undefined;

    onMounted(async () => {
        // Listen before reading, so a change in between is announced rather than lost.
        unlisten = await onThemeChanged(applyTheme);
        const result = await readSystemTheme();
        applyTheme(result.success ? result.data : null);
    });
    onUnmounted(() => {
        unlisten?.();
    });
}

/** Without a theme, Petal's own palette. */
function applyTheme(theme: SystemTheme | null): void {
    const root = document.documentElement;
    root.dataset['theme'] = theme === null ? 'default' : 'system';
    const surfaces = theme?.surfaces;
    const scheme = surfaces?.isDark === true ? 'dark' : 'light';
    const properties = {
        '--system-accent': theme?.accent,
        '--system-scheme': surfaces === undefined || surfaces === null ? null : scheme,
        '--system-bg': surfaces?.background,
        '--system-text': surfaces?.text,
        '--system-surface': surfaces?.toolbar,
        '--system-surface-text': surfaces?.toolbarText,
    };
    for (const [name, value] of Object.entries(properties)) {
        // A null value removes the property, and CSS falls back to its own system colour.
        root.style.setProperty(name, value ?? null);
    }
}
