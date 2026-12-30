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

type UserRow = {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
    state: 'active' | 'disabled';
    created_at: string;
};

type RepositoryRow = {
    id: number;
    name: string;
    owner_email: string;
    created_at: string;
};

type AuditRow = {
    id: number;
    action: string;
    actor_email: string;
    target_email: string | null;
    summary: string;
    created_at: string;
};

type Props = {
    invite_link: string | null;
    temp_password: string | null;
    users: UserRow[];
    repositories: RepositoryRow[];
    invites: Invite[];
    audit_events: AuditRow[];
    registration_mode: string;
    allowed_domains: string[];
};

function ActionButton({ action, label, danger }: { action: string; label: string; danger?: boolean }) {
    return (
        <Form action={action} method="post">
            {({ processing }) => (
                <button
                    type="submit"
                    disabled={processing}
                    className={`rounded-md border px-2 py-1 text-xs disabled:opacity-50 ${
                        danger
                            ? 'border-red-900 text-red-300 hover:bg-red-950/60'
                            : 'border-zinc-700 text-zinc-300 hover:bg-zinc-800'
                    }`}
                >
                    {label}
                </button>
            )}
        </Form>
    );
}

export default function Admin({
    invite_link,
    temp_password,
    users,
    repositories,
    invites,
    audit_events,
    registration_mode,
    allowed_domains,
}: Props) {
    return (
        <div className="mx-auto max-w-3xl">
            <header className="mb-8 flex items-center gap-2">
                <KilnMark className="h-6 w-6 text-amber-500" />
                <h1 className="font-mono text-xl text-amber-400">admin</h1>
            </header>

            {temp_password && (
                <div className="mb-6 rounded-md border border-amber-800 bg-amber-950/40 p-3">
                    <p className="mb-1 font-mono text-xs text-amber-300">
                        Temporary password — copy it now; it won't be shown again.
                    </p>
                    <code className="font-mono text-sm text-zinc-100">{temp_password}</code>
                </div>
            )}

            <section className="mb-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Users</h2>
                <ul className="space-y-2">
                    {users.map((user) => (
                        <li
                            key={user.id}
                            className="flex items-center justify-between gap-4 rounded-md border border-zinc-800 px-3 py-2"
                        >
                            <div>
                                <p className="font-mono text-sm text-zinc-200">
                                    {user.name} · {user.email}
                                </p>
                                <p className="font-mono text-xs text-zinc-500">
                                    {user.is_admin ? 'admin' : 'user'} · {user.state} · joined {user.created_at}
                                </p>
                            </div>
                            <div className="flex gap-2">
                                {user.is_admin ? (
                                    <ActionButton action={`/admin/users/${user.id}/demote`} label="demote" danger />
                                ) : (
                                    <ActionButton action={`/admin/users/${user.id}/promote`} label="promote" />
                                )}
                                {user.state === 'disabled' ? (
                                    <ActionButton action={`/admin/users/${user.id}/enable`} label="enable" />
                                ) : (
                                    <ActionButton action={`/admin/users/${user.id}/disable`} label="disable" danger />
                                )}
                                <ActionButton
                                    action={`/admin/users/${user.id}/reset-password`}
                                    label="reset password"
                                />
                                <ActionButton
                                    action={`/admin/users/${user.id}/revoke-tokens`}
                                    label="revoke tokens"
                                    danger
                                />
                            </div>
                        </li>
                    ))}
                    {users.length === 0 && <li className="text-sm text-zinc-500">No users yet.</li>}
                </ul>
            </section>

            <section className="mb-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Repositories</h2>
                <ul className="space-y-2">
                    {repositories.map((repository) => (
                        <li
                            key={repository.id}
                            className="flex items-center justify-between gap-4 rounded-md border border-zinc-800 px-3 py-2"
                        >
                            <div>
                                <p className="font-mono text-sm text-zinc-200">{repository.name}</p>
                                <p className="font-mono text-xs text-zinc-500">
                                    owner {repository.owner_email} · created {repository.created_at}
                                </p>
                            </div>
                        </li>
                    ))}
                    {repositories.length === 0 && <li className="text-sm text-zinc-500">No repositories yet.</li>}
                </ul>
            </section>

            <section className="mb-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Registration</h2>
                <p className="mb-4 text-sm text-zinc-400">
                    Who may register on this instance. In open mode, the allowed domains (one per line) limit which
                    email addresses may register; leave empty to allow any domain. Invites work in every mode.
                </p>

                <Form action="/admin/settings" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <select
                                name="registration_mode"
                                defaultValue={registration_mode}
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            >
                                <option value="open">open — anyone may register</option>
                                <option value="invite">invite — only with an invite link</option>
                                <option value="closed">closed — no registration</option>
                            </select>
                            {errors.registration_mode && (
                                <p className="text-xs text-red-400">{errors.registration_mode}</p>
                            )}
                            {allowed_domains.map((domain, index) => (
                                <input
                                    key={index}
                                    name="allowed_domains[]"
                                    defaultValue={domain}
                                    placeholder="Allowed domain, e.g. example.com"
                                    className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                />
                            ))}
                            <input
                                name="allowed_domains[]"
                                placeholder="Allowed domain, e.g. example.com (optional)"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            {errors.allowed_domains && <p className="text-xs text-red-400">{errors.allowed_domains}</p>}
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                            >
                                Save registration settings
                            </button>
                        </>
                    )}
                </Form>
            </section>

            <section className="mb-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Invites</h2>
                <p className="mb-4 text-sm text-zinc-400">
                    Single-use, expiring registration links. kiln stores only a SHA-256 of each token, so a minted link
                    is shown exactly once.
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

            <section className="mb-8 rounded-lg border border-zinc-800 p-5">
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

            <section className="rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Audit trail</h2>
                <ul className="space-y-2">
                    {audit_events.map((event) => (
                        <li
                            key={event.id}
                            className="rounded-md border border-zinc-800 px-3 py-2 font-mono text-xs text-zinc-400"
                        >
                            <span className="text-zinc-200">{event.action}</span> · {event.summary}
                            {event.target_email ? ` · ${event.target_email}` : ''} · by {event.actor_email} ·{' '}
                            {event.created_at}
                        </li>
                    ))}
                    {audit_events.length === 0 && <li className="text-sm text-zinc-500">No admin actions yet.</li>}
                </ul>
            </section>
        </div>
    );
}
