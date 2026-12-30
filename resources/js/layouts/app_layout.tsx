import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Button } from '../components/button';
import { CommandPalette } from '../components/command_palette';
import { KilnMark } from '../components/kiln_mark';

type AuthUser = { name: string; email: string; is_admin: boolean } | null;

/// The app shell: a fixed sidebar with the kiln mark, the history feed, and
/// settings, with the user and sign-out at the bottom.
export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<{ auth: { user: AuthUser }; admin_link: string | null }>();
    const { auth, admin_link } = page.props;
    // A refused action flashes its reason here, inline on the page the action
    // was fired from, instead of navigating to a full-page error.
    const flashError = (page.flash as { error?: unknown } | undefined)?.error;

    return (
        <div className="min-h-screen bg-kiln-bg text-kiln-text">
            <aside className="fixed inset-y-0 left-0 flex w-56 flex-col border-r border-kiln-border bg-kiln-surface/60 px-4 py-6">
                <Link href="/" className="flex items-center gap-2 font-mono text-lg text-ember-bright">
                    <KilnMark className="h-6 w-6 text-ember" />
                    kiln
                </Link>

                <nav aria-label="main" className="mt-10 space-y-1 font-mono text-sm">
                    <Link
                        href="/"
                        className="block rounded-md px-3 py-2 text-kiln-dim hover:bg-kiln-surface2 hover:text-ember-bright"
                    >
                        home
                    </Link>
                    <Link
                        href="/notifications"
                        className="block rounded-md px-3 py-2 text-kiln-dim hover:bg-kiln-surface2 hover:text-ember-bright"
                    >
                        notifications
                    </Link>
                    <Link
                        href="/sessions"
                        className="block rounded-md px-3 py-2 text-kiln-dim hover:bg-kiln-surface2 hover:text-ember-bright"
                    >
                        sessions
                    </Link>
                    <Link
                        href="/search"
                        className="block rounded-md px-3 py-2 text-kiln-dim hover:bg-kiln-surface2 hover:text-ember-bright"
                    >
                        search
                    </Link>
                    <Link
                        href="/settings"
                        className="block rounded-md px-3 py-2 text-kiln-dim hover:bg-kiln-surface2 hover:text-ember-bright"
                    >
                        settings
                    </Link>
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

            <main className="ml-56 px-8 py-10">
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

            <CommandPalette />
        </div>
    );
}
