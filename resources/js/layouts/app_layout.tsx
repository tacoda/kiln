import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { CommandPalette } from '../components/command_palette';
import { KilnMark } from '../components/kiln_mark';

type AuthUser = { name: string; email: string } | null;

/// The app shell: a fixed sidebar with the kiln mark, the journey feed, and
/// settings, with the user and sign-out at the bottom.
export default function AppLayout({ children }: { children: ReactNode }) {
    const { auth } = usePage<{ auth: { user: AuthUser } }>().props;

    return (
        <div className="min-h-screen bg-zinc-950 text-zinc-200">
            <aside className="fixed inset-y-0 left-0 flex w-56 flex-col border-r border-zinc-800 bg-zinc-900/60 px-4 py-6">
                <Link href="/" className="flex items-center gap-2 font-mono text-lg text-amber-400">
                    <KilnMark className="h-6 w-6 text-amber-500" />
                    kiln
                </Link>

                <nav className="mt-10 space-y-1 font-mono text-sm">
                    <Link
                        href="/"
                        className="block rounded-md px-3 py-2 text-zinc-300 hover:bg-zinc-800 hover:text-amber-300"
                    >
                        home
                    </Link>
                    <Link
                        href="/notifications"
                        className="block rounded-md px-3 py-2 text-zinc-300 hover:bg-zinc-800 hover:text-amber-300"
                    >
                        notifications
                    </Link>
                    <Link
                        href="/sessions"
                        className="block rounded-md px-3 py-2 text-zinc-300 hover:bg-zinc-800 hover:text-amber-300"
                    >
                        sessions
                    </Link>
                    <Link
                        href="/search"
                        className="block rounded-md px-3 py-2 text-zinc-300 hover:bg-zinc-800 hover:text-amber-300"
                    >
                        search
                    </Link>
                    <Link
                        href="/settings"
                        className="block rounded-md px-3 py-2 text-zinc-300 hover:bg-zinc-800 hover:text-amber-300"
                    >
                        settings
                    </Link>
                </nav>

                <p className="mt-4 px-3 font-mono text-[10px] text-zinc-600">
                    <kbd className="rounded border border-zinc-700 px-1">⌘K</kbd> to navigate anywhere
                </p>

                <div className="mt-auto border-t border-zinc-800 pt-4">
                    {auth?.user && (
                        <>
                            <p className="px-3 font-mono text-xs text-zinc-400">{auth.user.name}</p>
                            <p className="px-3 font-mono text-xs text-zinc-600">{auth.user.email}</p>
                            <Form action="/logout" method="post" className="mt-2">
                                <button
                                    type="submit"
                                    className="w-full rounded-md px-3 py-1.5 text-left font-mono text-xs text-zinc-500 hover:bg-zinc-800 hover:text-zinc-300"
                                >
                                    sign out
                                </button>
                            </Form>
                        </>
                    )}
                </div>
            </aside>

            <main className="ml-56 px-8 py-10">{children}</main>

            <CommandPalette />
        </div>
    );
}
