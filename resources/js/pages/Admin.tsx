import { Form } from '@inertiajs/react';

import { KilnMark } from '../components/kiln_mark';

type Invite = {
    id: number;
    email: string | null;
    status: 'pending' | 'used' | 'expired' | 'revoked';
    expires_at: string;
    created_at: string;
    used_at: string | null;
    used_by_email: string | null;
};

type Props = {
    invite_link: string | null;
    invites: Invite[];
};

export default function Admin({ invite_link, invites }: Props) {
    return (
        <div className="mx-auto max-w-2xl">
            <header className="mb-8 flex items-center gap-2">
                <KilnMark className="h-6 w-6 text-amber-500" />
                <h1 className="font-mono text-xl text-amber-400">admin</h1>
            </header>

            <section className="mb-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Invites</h2>
                <p className="mb-4 text-sm text-zinc-400">
                    Single-use, expiring registration links. kiln stores only a SHA-256 of each token, so a minted
                    link is shown exactly once.
                </p>

                {invite_link && (
                    <div className="mb-4 rounded-md border border-amber-800 bg-amber-950/40 p-3">
                        <p className="mb-1 font-mono text-xs text-amber-300">Copy it now; it won't be shown again.</p>
                        <code className="font-mono text-sm text-zinc-100">{invite_link}</code>
                    </div>
                )}

                <Form action="/admin/invites" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <input
                                name="email"
                                type="email"
                                placeholder="Email to bind the invite to (optional)"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            {errors.email && <p className="text-xs text-red-400">{errors.email}</p>}
                            <input
                                name="expires_in_hours"
                                type="number"
                                min={1}
                                placeholder="Expires in hours"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            {errors.expires_in_hours && (
                                <p className="text-xs text-red-400">{errors.expires_in_hours}</p>
                            )}
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                            >
                                Create invite
                            </button>
                        </>
                    )}
                </Form>
            </section>

            <section className="rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Invite list</h2>
                <ul className="space-y-2">
                    {invites.map((invite) => (
                        <li
                            key={invite.id}
                            className="flex items-center justify-between gap-4 rounded-md border border-zinc-800 px-3 py-2"
                        >
                            <div>
                                <p className="font-mono text-sm text-zinc-200">{invite.email ?? 'anyone'}</p>
                                <p className="font-mono text-xs text-zinc-500">
                                    {invite.status}
                                    {invite.used_by_email ? ` · used by ${invite.used_by_email}` : ''} · expires{' '}
                                    {invite.expires_at}
                                </p>
                            </div>
                            {invite.status === 'pending' && (
                                <Form action={`/admin/invites/${invite.id}/revoke`} method="post">
                                    {({ processing }) => (
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="rounded-md border border-zinc-700 px-3 py-1 text-xs text-zinc-300 hover:bg-zinc-800"
                                        >
                                            revoke
                                        </button>
                                    )}
                                </Form>
                            )}
                        </li>
                    ))}
                    {invites.length === 0 && <li className="text-sm text-zinc-500">No invites yet.</li>}
                </ul>
            </section>
        </div>
    );
}
