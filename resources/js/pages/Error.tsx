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
        <div className="flex min-h-screen items-center justify-center bg-kiln-bg px-6 text-kiln-text">
            <main className="max-w-md rounded-lg border border-kiln-border bg-kiln-surface/60 p-8 text-center">
                <KilnMark className="mx-auto h-10 w-10 text-ember" aria-hidden="true" />
                <p className="mt-4 font-mono text-4xl text-ember-bright">{error.status}</p>
                <p className="mt-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">{error.message}</p>
                {HINTS[error.status] && <p className="mt-4 text-sm text-kiln-dim">{HINTS[error.status]}</p>}
                <div className="mt-6 flex justify-center gap-3">
                    <Link
                        href="/"
                        className="rounded-md bg-ember px-4 py-2 text-xs font-medium text-kiln-bg hover:bg-ember-bright"
                    >
                        back to the dashboard
                    </Link>
                    {error.status === 409 && (
                        <Link
                            href="/settings"
                            className="rounded-md border border-kiln-border-bright px-4 py-2 font-mono text-xs text-kiln-dim hover:border-ember"
                        >
                            settings
                        </Link>
                    )}
                </div>
            </main>
        </div>
    );
}
