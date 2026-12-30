import { Form, Link, usePage } from '@inertiajs/react';

import { Button } from '../components/button';
import { EmptyState } from '../components/empty_state';
import { KIND_LABELS } from '../components/kind_labels';
import { SampleChecklist } from '../components/sample_checklist';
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
    link: string;
    journey_event: { id: number; kind: string; summary: string; created_at: string };
};

type SampleAction = { label: string; method: string; href: string };

type Props = {
    change_requests: ChangeRequestItem[];
    repositories: RepositoryItem[];
    notification_items: NotificationItem[];
    sample_action: SampleAction;
    sample: { id: number; name: string; link: string } | null;
};

/// The home: one primary way to start a repository, then everything already
/// in flight — open changes with their latest check, the repositories with
/// their open-change counts, and what the kiln has told you lately.
export default function Dashboard({
    change_requests,
    repositories,
    notification_items: notifications,
    sample_action,
    sample,
}: Props) {
    const isNew = repositories.length === 0;
    // Refusals (e.g. a failed sample seed) come back in the shared errors, so
    // the dashboard reports them inline next to the action that caused them.
    const { errors } = usePage<{ errors: Record<string, string> }>().props;
    const errorMessages = Object.values(errors ?? {});

    return (
        <div className="mx-auto max-w-3xl">
            <div className="flex flex-wrap items-center justify-between gap-2">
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

            {errorMessages.length > 0 && (
                <div
                    role="alert"
                    className="mt-4 rounded-md border border-kiln-danger/60 bg-kiln-surface px-4 py-3 font-mono text-xs text-kiln-danger"
                >
                    {errorMessages.map((message) => (
                        <p key={message}>{message}</p>
                    ))}
                </div>
            )}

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
                        <div className="mt-4 flex flex-wrap items-center justify-center gap-2">
                            <Link
                                href="/repositories/new"
                                className="inline-block rounded-md border border-kiln-border-bright bg-kiln-surface px-4 py-2 font-mono text-xs text-kiln-text hover:border-ember hover:text-ember-bright"
                            >
                                New repository
                            </Link>
                            <Form action={sample_action.href} method="post">
                                <Button type="submit" className="px-4 py-2 text-xs">
                                    {sample_action.label}
                                </Button>
                            </Form>
                        </div>
                    </EmptyState>
                </div>
            )}

            {sample && (
                <div className="mt-8">
                    <SampleChecklist repositoryId={sample.id} />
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
                                className="block break-words rounded-md border border-kiln-border px-4 py-3 hover:border-ember"
                            >
                                <span className="font-mono text-xs text-kiln-muted">#{change_request.number}</span>{' '}
                                <span className="text-sm text-kiln-text">{change_request.title}</span>
                                <span className="ml-3 break-all font-mono text-xs text-kiln-muted">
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
                                className="block break-words rounded-md border border-kiln-border px-4 py-3 hover:border-ember"
                            >
                                <span className="break-all font-mono text-sm text-ember-bright">{repository.name}</span>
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
                <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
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
                                <span className="min-w-0 break-words text-sm text-kiln-dim">
                                    {notification.journey_event.summary}
                                </span>
                                <span className="ml-auto shrink-0 font-mono text-xs text-kiln-muted">
                                    {new Date(notification.journey_event.created_at).toLocaleString()}
                                </span>
                            </>
                        );

                        return (
                            <li
                                key={notification.id}
                                className="flex flex-wrap items-baseline gap-2 border-l-2 border-ember/50 pl-3"
                            >
                                {/* Opening a notification marks it read and opens its target. */}
                                <Link
                                    href={`/notifications/${notification.id}/read`}
                                    method="post"
                                    data={{ next: notification.link }}
                                    className="flex min-w-0 flex-1 flex-wrap items-baseline gap-2 hover:underline"
                                >
                                    {body}
                                </Link>
                            </li>
                        );
                    })}
                </ul>
            </section>
        </div>
    );
}
