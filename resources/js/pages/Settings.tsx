import { Form } from '@inertiajs/react';

import { KilnMark } from '../components/kiln_mark';

type Props = {
    name: string;
    email: string;
    has_git_token: boolean;
    git_token: string | null;
};

export default function Settings({ name, email, has_git_token, git_token }: Props) {
    return (
        <main className="mx-auto min-h-screen max-w-2xl bg-zinc-950 px-6 py-10 text-zinc-200">
            <header className="mb-8 flex items-center gap-2">
                <KilnMark className="h-6 w-6 text-amber-500" />
                <h1 className="font-mono text-xl text-amber-400">settings</h1>
            </header>

            <section className="mb-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Account</h2>
                <p className="font-mono text-sm text-zinc-400">
                    {name} · {email}
                </p>
            </section>

            <section className="rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Git access token</h2>
                <p className="mb-4 text-sm text-zinc-400">
                    Authenticates pushes over git's smart HTTP protocol. kiln stores only
                    a SHA-256 of the token, so a minted one is shown exactly once.
                </p>

                {git_token && (
                    <div className="mb-4 rounded-md border border-amber-800 bg-amber-950/40 p-3">
                        <p className="mb-1 font-mono text-xs text-amber-300">Copy it now; it won't be shown again.</p>
                        <code className="font-mono text-sm text-zinc-100">{git_token}</code>
                    </div>
                )}

                <Form action="/settings/tokens" method="post">
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                        >
                            {has_git_token ? 'Replace token' : 'Create token'}
                        </button>
                    )}
                </Form>
            </section>
        </main>
    );
}
