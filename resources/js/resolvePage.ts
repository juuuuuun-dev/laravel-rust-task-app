import type { ComponentType } from 'react';

type PageModule = { default: ComponentType };

// Replaces the resolver `@inertiajs/vite` would inject, which also ships the tests that sit beside the pages.
const pages = import.meta.glob<PageModule>(['./pages/**/*.tsx', '!./pages/**/*.test.tsx']);

export async function resolvePage(name: string): Promise<ComponentType> {
    const page = pages[`./pages/${name}.tsx`];

    if (!page) {
        throw new Error(`Page not found: ${name}`);
    }

    return (await page()).default;
}
