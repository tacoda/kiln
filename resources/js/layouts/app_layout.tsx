import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';
import type { MouseEvent, ReactNode } from 'react';

import { Button } from '../components/button';
import { CommandPalette } from '../components/command_palette';
import { KilnMark } from '../components/kiln_mark';
import { MobileDrawer } from '../components/mobile_drawer';
import type { NavItem } from '../components/mobile_drawer';

type AuthUser = { name: string; email: string; is_admin: boolean } | null;

// One nav list for the sidebar and the drawer, so the two never drift apart.
const NAV_ITEMS: NavItem[] = [
    { href: '/', label: 'home' },
    { href: '/notifications', label: 'notifications' },
    { href: '/sessions', label: 'sessions' },
    { href: '/search', label: 'search' },
    { href: '/settings', label: 'settings' },
];

/// The app shell: below md a top bar with a menu button opening the drawer,
/// at md and up a fixed sidebar with the kiln mark, the history feed, and
/// settings, with the user and sign-out at the bottom. The shell owns the
/// document's single <main> landmark and its skip-to-content link.
export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<{ auth: { user: AuthUser }; admin_link: string | null }>();
    const { auth, admin_link } = page.props;
    const [drawerOpen, setDrawerOpen] = useState(false);

    // A refused action flashes its reason here, inline on the page the action
    // was fired from, instead of navigating to a full-page error.
    const flashError = (page.flash as { error?: unknown } | undefined)?.error;

    const skipToContent = (event: MouseEvent<HTMLAnchorElement>) => {
        event.preventDefault();
        const main = document.getElementById('main-content');
        if (main) {
            main.focus();
            window.history.replaceState(null, '', '#main-content');
        }
    };

    return (
        <div className="min-h-screen overflow-x-clip bg-kiln-bg text-kiln-text">
            <a
                href="#main-content"
                onClick={skipToContent}
                className="sr-only focus:not-sr-only focus:absolute focus:left-2 focus:top-2 focus:z-[60] focus:rounded-md focus:border focus:border-kiln-border-bright focus:bg-kiln-surface focus:px-3 focus:py-2 focus:font-mono focus:text-sm focus:text-ember-bright"
            >
                skip to content
            </a>

            <header className="sticky top-0 z-40 flex items-center gap-2 border-b border-kiln-border bg-kiln-surface/80 px-4 py-3 md:hidden">
                <Link href="/" className="flex items-center gap-2 font-mono text-lg text-ember-bright">
                    <KilnMark className="h-5 w-5 text-ember" />
                    kiln
                </Link>
                <Button
                    variant="ghost"
                    aria-label="menu"
                    aria-expanded={drawerOpen}
                    aria-controls="mobile-drawer"
                    className="ml-auto px-2 py-1.5"
                    onClick={() => setDrawerOpen(true)}
                >
                    <svg viewBox="0 0 24 24" fill="none" className="h-5 w-5" aria-hidden="true">
                        <path
                            d="M4 7h16M4 12h16M4 17h16"
                            stroke="currentColor"
                            strokeWidth="1.6"
                            strokeLinecap="round"
                        />
                    </svg>
                </Button>
            </header>

            <aside className="fixed inset-y-0 left-0 hidden w-56 flex-col border-r border-kiln-border bg-kiln-surface/60 px-4 py-6 md:flex">
                <Link href="/" className="flex items-center gap-2 font-mono text-lg text-ember-bright">
                    <KilnMark className="h-6 w-6 text-ember" />
                    kiln
                </Link>

                <nav aria-label="main" className="mt-10 space-y-1 font-mono text-sm">
                    {NAV_ITEMS.map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            className="block rounded-md px-3 py-2 text-kiln-dim hover:bg-kiln-surface2 hover:text-ember-bright"
                        >
                            {item.label}
                        </Link>
                    ))}
                    {auth?.user?.is_admin && admin_link && (
                        <Link
                            href={admin_link}
                            className="block rounded-md px-3 py-2 text-zinc-300 hover:bg-zinc-800 hover:text-amber-300"
                        >
                            admin
                        </Link>
                    )}
                </nav>

                <p className="mt-4 px-3 font-mono text-[10px] text-kiln-muted">
                    <kbd className="rounded border border-kiln-border-bright px-1">⌘K</kbd> to navigate anywhere
                </p>

                <div className="mt-auto border-t border-kiln-border pt-4">
                    {auth?.user && (
                        <>
                            <p className="px-3 font-mono text-xs text-kiln-dim">{auth.user.name}</p>
                            <p className="px-3 font-mono text-xs text-kiln-muted">{auth.user.email}</p>
                            <Form action="/logout" method="post" className="mt-2">
                                <Button
                                    type="submit"
                                    variant="ghost"
                                    className="w-full justify-start px-3 py-1.5 text-xs"
                                >
                                    sign out
                                </Button>
                            </Form>
                        </>
                    )}
                </div>
            </aside>

            <main id="main-content" tabIndex={-1} className="px-4 py-6 md:ml-56 md:px-8 md:py-10">
                {typeof flashError === 'string' && (
                    <div
                        role="alert"
                        className="mb-4 rounded-lg border border-kiln-danger/50 bg-kiln-danger/10 px-4 py-3 font-mono text-xs text-kiln-danger"
                    >
                        {flashError}
                    </div>
                )}
                {children}
            </main>

            <MobileDrawer
                open={drawerOpen}
                onClose={() => setDrawerOpen(false)}
                items={NAV_ITEMS}
                user={auth?.user ?? null}
            />

            <CommandPalette />
        </div>
    );
}
