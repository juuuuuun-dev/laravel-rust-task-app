import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { resolvePage } from './resolvePage';

void createInertiaApp({
    resolve: resolvePage,
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
