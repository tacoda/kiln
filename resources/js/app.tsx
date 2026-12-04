import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { echo } from '@inertiajs/react/echo';
import { configureEcho } from '@laravel/echo-react';
import type { ReactNode } from 'react';

import AppLayout from './layouts/app_layout';

configureEcho({
    broadcaster: 'reverb',
    namespace: false,
});

type PageModule = { default: (props: any) => ReactNode };

// The persistent app shell wraps every page except auth and error pages.
void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
    live: echo(),
    resolve: (name) => {
        const pages = import.meta.glob<PageModule>('./pages/**/*.tsx', { eager: true });
        const page = pages[`./pages/${name}.tsx`];

        if (!name.startsWith('Auth/') && name !== 'Error') {
            const Page = page.default;

            return {
                ...page,
                default: (props: any) => (
                    <AppLayout>
                        <Page {...props} />
                    </AppLayout>
                ),
            };
        }

        return page;
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
