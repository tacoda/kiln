import { Link } from '@inertiajs/react';

import { EmptyState } from '../components/empty_state';
import { KIND_LABELS } from '../components/kind_labels';
import { StatusBadge } from '../components/status_badge';

type RepositoryItem = {
    id: number;
    name: string;
    description: string | null;
    link: string;
    open_change_count: number;
};

type ChangeRequestItem = {
    id: number;
    number: number;
    title: string;
    head_branch: string;
    base_branch: string;
    state: string;
    repository: { id: number; name: string };
    link: string;
    latest_check: { id: number; status: string } | null;
};

type NotificationItem = {
    id: number;
    read_at: string | null;
    link: string | null;
    journey_event: { id: number; kind: string; summary: string; created_at: string };
};

type Props = {
    change_requests: ChangeRequestItem[];
    repositories: RepositoryItem[];
    notifications: NotificationItem[];
};

/// The home: one primary way to start a repository, then everything already
/// in flight — open changes with their latest check, the repositories with
/// their open-change counts, and what the kiln has told you lately.
export default function Dashboard({ change_requests, repositories, notifications }: Props) {
    const isNew = repositories.length === 0;

    return (
        <div className="mx-auto max-w-3xl">
            <div className="flex items-center justify-between">
                <div>
                    <h1 className="font-mono text-2xl text-ember-bright">dashboard</h1>
                    <p className="mt-1 text-sm text-kiln-muted">
                        Your repositories, open changes, and what the kiln is telling you.
                    </p>
                </div>
                <Link
                    href="/repositories/new"
                    className="rounded-md border border-ember bg-ember px-4 py-2 font-mono text-sm text-kiln-bg hover:bg-ember-bright"
                >
                    New repository
                </Link>
            </div>

            {isNew && (
                <div className="mt-8">
                    <EmptyState hint="Three steps and your work lands on passing evidence:">
                        <ol className="space-y-1 text-left text-sm text-kiln-dim">
                            <li>
                                <span className="mr-2 font-mono text-xs text-ember-bright">1</span>Open a change request
                            </li>
                            <li>
                                <span className="mr-2 font-mono text-xs text-ember-bright">2</span>Commit in the browser
                            </li>
                            <li>
                                <span className="mr-2 font-mono text-xs text-ember-bright">3</span>Land on passing
                                evidence
                            </li>
                        </ol>
                        <Link
                            href="/repositories/new"
                            className="mt-4 inline-block rounded-md border border-kiln-border-bright bg-kiln-surface px-4 py-2 font-mono text-xs text-kiln-text hover:border-ember hover:text-ember-bright"
                        >
                            New repository
                        </Link>
                    </EmptyState>
                </div>
            )}

            <section className="mt-8">
                <h2 className="mb-3 font-mono text-xs uppercase tracking-wider text-kiln-muted">
                    open change requests
                </h2>
                {change_requests.length === 0 && (
                    <p className="text-sm text-kiln-muted">
                        Nothing in the kiln right now — open a change request from a repository below.
                    </p>
                )}
                <ul className="space-y-2">
                    {change_requests.map((change_request) => (
                        <li key={change_request.id}>
                            <Link
                                href={change_request.link}
                                className="block rounded-md border border-kiln-border px-4 py-3 hover:border-ember"
                            >
                                <span className="font-mono text-xs text-kiln-muted">#{change_request.number}</span>{' '}
                                <span className="text-sm text-kiln-text">{change_request.title}</span>
                                <span className="ml-3 font-mono text-xs text-kiln-muted">
                                    {change_request.repository.name} · {change_request.head_branch}
                                </span>
                                <span className="ml-3 inline-flex items-center gap-2">
                                    <StatusBadge status={change_request.state} />
                                    {change_request.latest_check ? (
                                        <StatusBadge status={change_request.latest_check.status} />
                                    ) : (
                                        <span className="font-mono text-xs text-kiln-muted">no checks yet</span>
                                    )}
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            </section>

            <section className="mt-8">
                <h2 className="mb-3 font-mono text-xs uppercase tracking-wider text-kiln-muted">repositories</h2>
                {repositories.length === 0 && !isNew && (
                    <p className="text-sm text-kiln-muted">No repositories yet — create one to get started.</p>
                )}
                <ul className="space-y-2">
                    {repositories.map((repository) => (
                        <li key={repository.id}>
                            <Link
                                href={repository.link}
                                className="block rounded-md border border-kiln-border px-4 py-3 hover:border-ember"
                            >
                                <span className="font-mono text-sm text-ember-bright">{repository.name}</span>
                                {repository.description && (
                                    <span className="ml-3 text-sm text-kiln-dim">{repository.description}</span>
                                )}
                                <span className="ml-3 font-mono text-xs text-kiln-muted">
                                    {repository.open_change_count === 0
                                        ? 'no open changes'
                                        : `${repository.open_change_count} open ${repository.open_change_count === 1 ? 'change' : 'changes'}`}
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            </section>

            <section className="mt-8">
                <div className="mb-3 flex items-center justify-between">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">notifications</h2>
                    <Link href="/notifications" className="font-mono text-xs text-ember-bright hover:underline">
                        view all →
                    </Link>
                </div>
                {notifications.length === 0 && (
                    <p className="text-sm text-kiln-muted">Nothing unread — the kiln is quiet.</p>
                )}
                <ul className="space-y-1">
                    {notifications.map((notification) => {
                        const body = (
                            <>
                                <span className="font-mono text-xs text-ember-bright">
                                    {KIND_LABELS[notification.journey_event.kind] ?? notification.journey_event.kind}
                                </span>
                                <span className="text-sm text-kiln-dim">{notification.journey_event.summary}</span>
                                <span className="ml-auto font-mono text-xs text-kiln-muted">
                                    {new Date(notification.journey_event.created_at).toLocaleString()}
                                </span>
                            </>
                        );

                        return (
                            <li
                                key={notification.id}
                                className="flex items-baseline gap-2 border-l-2 border-ember/50 pl-3"
                            >
                                {notification.link ? (
                                    <Link
                                        href={notification.link}
                                        className="flex flex-1 items-baseline gap-2 hover:underline"
                                    >
                                        {body}
                                    </Link>
                                ) : (
                                    body
                                )}
                            </li>
                        );
                    })}
                </ul>
            </section>
        </div>
    );
}
