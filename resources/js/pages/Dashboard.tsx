import { Form, Link } from '@inertiajs/react';

import { EmptyState } from '../components/empty_state';
import { KIND_LABELS } from '../components/kind_labels';

type Repository = {
    id: number;
    name: string;
    description: string | null;
};

type JourneyEvent = {
    id: number;
    kind: string;
    summary: string;
    created_at: string;
    repository: { name: string };
    actor?: { name: string } | null;
};

type ChangeRequestSummary = {
    id: number;
    number: number;
    title: string;
    head_branch: string;
    state: string;
    repository: { name: string };
};

type NotificationItem = {
    id: number;
    read_at: string | null;
    journey_event: { kind: string; summary: string; created_at: string };
};

type Props = {
    repositories: Repository[];
    change_requests: ChangeRequestSummary[];
    notifications: NotificationItem[];
    journey: JourneyEvent[];
};

export default function Dashboard({ repositories, change_requests, notifications, journey }: Props) {
    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="font-mono text-2xl text-amber-400">dashboard</h1>
            <p className="mt-1 text-sm text-zinc-500">
                Your repositories, open changes, and what the kiln is telling you.
            </p>

            <section className="mt-8">
                <h2 className="mb-3 font-mono text-xs uppercase tracking-wider text-zinc-500">open change requests</h2>
                {change_requests.length === 0 && (
                    <p className="text-sm text-zinc-600">Nothing in the kiln right now.</p>
                )}
                <ul className="space-y-2">
                    {change_requests.map((change_request) => (
                        <li key={change_request.id}>
                            <Link
                                href={`/change-requests/${change_request.id}`}
                                className="block rounded-md border border-zinc-800 px-4 py-3 hover:border-zinc-600"
                            >
                                <span className="font-mono text-xs text-zinc-500">#{change_request.number}</span>{' '}
                                <span className="text-sm text-zinc-200">{change_request.title}</span>
                                <span className="ml-3 font-mono text-xs text-zinc-600">
                                    {change_request.repository.name} · {change_request.head_branch}
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            </section>

            <section className="mt-8">
                <div className="mb-3 flex items-center justify-between">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-zinc-500">notifications</h2>
                    <Link href="/notifications" className="font-mono text-xs text-amber-300 hover:underline">
                        view all →
                    </Link>
                </div>
                {notifications.length === 0 && (
                    <p className="text-sm text-zinc-600">Nothing unread — the kiln is quiet.</p>
                )}
                <ul className="space-y-1">
                    {notifications.map((notification) => (
                        <li
                            key={notification.id}
                            className="flex items-baseline gap-2 border-l-2 border-amber-500/50 pl-3"
                        >
                            <span className="font-mono text-xs text-amber-400">
                                {KIND_LABELS[notification.journey_event.kind] ?? notification.journey_event.kind}
                            </span>
                            <span className="text-sm text-zinc-300">{notification.journey_event.summary}</span>
                            <span className="ml-auto font-mono text-xs text-zinc-600">
                                {new Date(notification.journey_event.created_at).toLocaleString()}
                            </span>
                        </li>
                    ))}
                </ul>
            </section>

            <section className="mt-8">
                <h2 className="mb-3 font-mono text-xs uppercase tracking-wider text-zinc-500">journey</h2>
                <p className="-mt-2 mb-3 text-sm text-zinc-500">
                    Everything that happens to your changes, as it happens.
                </p>

                {journey.length === 0 && (
                    <EmptyState hint="Nothing on the journey yet — open a change request to get one firing.">
                        <Link
                            href="#new-repository"
                            className="rounded-md bg-amber-500 px-4 py-2 text-xs font-medium text-zinc-950 hover:bg-amber-400"
                        >
                            Create a repository
                        </Link>
                    </EmptyState>
                )}
                <ol className="space-y-1 border-l border-zinc-800 pl-5">
                    {journey.map((event) => (
                        <li key={event.id} className="relative py-1">
                            <span className="absolute -left-[23px] top-3 h-1.5 w-1.5 rounded-full bg-amber-500" />
                            <p className="text-sm text-zinc-300">
                                <span className="font-mono text-xs text-amber-400">
                                    {KIND_LABELS[event.kind] ?? event.kind}
                                </span>{' '}
                                {event.summary}
                            </p>
                            <p className="font-mono text-xs text-zinc-600">
                                {event.repository.name}
                                {event.actor?.name ? ` · ${event.actor.name}` : ''} ·{' '}
                                {new Date(event.created_at).toLocaleString()}
                            </p>
                        </li>
                    ))}
                </ol>
            </section>

            <section id="new-repository" className="mt-10 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-4 font-mono text-xs uppercase tracking-wider text-zinc-500">New repository</h2>
                <Form action="/repositories" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <div className="flex gap-3">
                                <input
                                    name="name"
                                    placeholder="repository-name"
                                    className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                />
                                <input
                                    name="description"
                                    placeholder="Description (optional)"
                                    className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm"
                                />
                            </div>
                            <textarea
                                name="commands"
                                rows={3}
                                placeholder={'One build command per line, e.g.\nmake build\nmake test'}
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            <input
                                name="import_url"
                                placeholder="Import from a URL (optional) — https://github.com/owner/repo"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            <fieldset className="rounded-md border border-zinc-800 p-3">
                                <legend className="px-1 font-mono text-xs text-zinc-500">Mirror (optional)</legend>
                                <div className="flex gap-3">
                                    <select
                                        name="mirror_forge"
                                        className="rounded-md border border-zinc-700 bg-zinc-900 px-2 py-2 font-mono text-sm"
                                    >
                                        <option value="">no mirror</option>
                                        <option value="github">GitHub</option>
                                        <option value="gitlab">GitLab</option>
                                        <option value="bitbucket">Bitbucket</option>
                                        <option value="gitea">Gitea</option>
                                    </select>
                                    <input
                                        name="mirror_remote"
                                        placeholder="owner/repo"
                                        className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                    />
                                    <input
                                        name="mirror_token"
                                        type="password"
                                        placeholder="Access token"
                                        className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                    />
                                    <input
                                        name="mirror_branch"
                                        placeholder="Branch (defaults to the trunk)"
                                        className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                    />
                                </div>
                            </fieldset>
                            {errors.name && <p className="text-sm text-red-400">{errors.name}</p>}
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                            >
                                Create repository
                            </button>
                        </>
                    )}
                </Form>
            </section>

            <section className="mt-10">
                <h2 className="mb-4 font-mono text-xs uppercase tracking-wider text-zinc-500">Repositories</h2>
                {repositories.length === 0 && <EmptyState hint="No repositories yet — create one above." />}
                <ul className="space-y-2">
                    {repositories.map((repository) => (
                        <li key={repository.id}>
                            <Link
                                href={`/repositories/${repository.id}`}
                                className="block rounded-md border border-zinc-800 px-4 py-3 hover:border-zinc-600"
                            >
                                <span className="font-mono text-sm text-amber-300">{repository.name}</span>
                                {repository.description && (
                                    <span className="ml-3 text-sm text-zinc-400">{repository.description}</span>
                                )}
                            </Link>
                        </li>
                    ))}
                </ul>
            </section>
        </div>
    );
}
