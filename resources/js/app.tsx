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
}).then(() => {
    // The server renders the page object into <script data-page="app"> and
    // the client reads it once at boot. Mirror it onto the root element's
    // data-page attribute — the classic Inertia contract — and keep it
    // current on every visit, so the live page props stay readable from the
    // DOM root.
    if (typeof document === 'undefined') return;

    const script = document.querySelector('script[data-page="app"]');
    const root = document.getElementById('app');

    if (!script || !root) return;

    script.removeAttribute('data-page');

    const mirror = (page: unknown) => root.setAttribute('data-page', JSON.stringify(page));

    if (script.textContent) {
        try {
            mirror(JSON.parse(script.textContent));
        } catch {
            // an unreadable initial page leaves the attribute off; the next
            // visit mirrors it again
        }
    }

    // `navigate` fires after the page has swapped (and on history restores),
    // so the attribute always mirrors the page that is actually rendered.
    router.on('navigate', (event) => mirror(event.detail.page));
});

// After every Inertia navigation, land keyboard and screen-reader focus on
// the shell-owned main landmark — unless focus is already inside it or inside
// an open overlay, or nothing is focused at all (the browser then keeps its
// own tab order, which starts at the skip link at the top of the document).
router.on('finish', () => {
    if (typeof document === 'undefined') {
        return;
    }

    const main = document.getElementById('main-content');
    const active = document.activeElement;

    if (main && active && active !== document.body && !main.contains(active) && !active.closest('[role="dialog"]')) {
        main.focus();
    }
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
