import { Link } from '@inertiajs/react';

import { KilnMark } from '../components/kiln_mark';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

/// What each status means inside the kiln, so no abort is ever a bare
/// reason phrase.
const HINTS: Record<number, string> = {
    403: 'You are not allowed to do that in this repository.',
    404: 'That page has cooled off — it may have moved or landed.',
    409: 'The kiln refused this. Read the message, adjust, and fire again.',
    419: 'Your session expired — sign in and try again.',
    429: 'Too many requests — give the kiln a moment.',
    500: 'Something cracked in the kiln. The details are in the server log.',
    503: 'The kiln is upgrading — back in a minute.',
};

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-950 px-6 text-zinc-200">
            <main className="max-w-md rounded-lg border border-zinc-800 bg-zinc-900/60 p-8 text-center">
                <KilnMark className="mx-auto h-10 w-10 text-amber-500" />
                <p className="mt-4 font-mono text-4xl text-amber-400">{error.status}</p>
                <p className="mt-2 font-mono text-xs uppercase tracking-wider text-zinc-500">{error.message}</p>
                {HINTS[error.status] && <p className="mt-4 text-sm text-zinc-400">{HINTS[error.status]}</p>}
                <div className="mt-6 flex justify-center gap-3">
                    <Link
                        href="/"
                        className="rounded-md bg-amber-500 px-4 py-2 text-xs font-medium text-zinc-950 hover:bg-amber-400"
                    >
                        back to the dashboard
                    </Link>
                    {error.status === 409 && (
                        <Link
                            href="/settings"
                            className="rounded-md border border-zinc-700 px-4 py-2 font-mono text-xs text-zinc-300 hover:border-zinc-500"
                        >
                            settings
                        </Link>
                    )}
                </div>
            </main>
        </div>
    );
}
