import { Form, Link } from '@inertiajs/react';

import { Button } from '../components/button';
import { EmptyState } from '../components/empty_state';
import { FormField } from '../components/form_field';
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
            <h1 className="font-mono text-2xl text-ember-bright">dashboard</h1>
            <p className="mt-1 text-sm text-kiln-muted">
                Your repositories, open changes, and what the kiln is telling you.
            </p>

            <section className="mt-8">
                <h2 className="mb-3 font-mono text-xs uppercase tracking-wider text-kiln-muted">
                    open change requests
                </h2>
                {change_requests.length === 0 && (
                    <p className="text-sm text-kiln-muted">Nothing in the kiln right now.</p>
                )}
                <ul className="space-y-2">
                    {change_requests.map((change_request) => (
                        <li key={change_request.id}>
                            <Link
                                href={`/change-requests/${change_request.id}`}
                                className="block rounded-md border border-kiln-border px-4 py-3 hover:border-ember"
                            >
                                <span className="font-mono text-xs text-kiln-muted">#{change_request.number}</span>{' '}
                                <span className="text-sm text-kiln-text">{change_request.title}</span>
                                <span className="ml-3 font-mono text-xs text-kiln-muted">
                                    {change_request.repository.name} · {change_request.head_branch}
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
                    {notifications.map((notification) => (
                        <li key={notification.id} className="flex items-baseline gap-2 border-l-2 border-ember/50 pl-3">
                            <span className="font-mono text-xs text-ember-bright">
                                {KIND_LABELS[notification.journey_event.kind] ?? notification.journey_event.kind}
                            </span>
                            <span className="text-sm text-kiln-dim">{notification.journey_event.summary}</span>
                            <span className="ml-auto font-mono text-xs text-kiln-muted">
                                {new Date(notification.journey_event.created_at).toLocaleString()}
                            </span>
                        </li>
                    ))}
                </ul>
            </section>

            <section className="mt-8">
                <h2 className="mb-3 font-mono text-xs uppercase tracking-wider text-kiln-muted">journey</h2>
                <p className="-mt-2 mb-3 text-sm text-kiln-muted">
                    Everything that happens to your changes, as it happens.
                </p>

                {journey.length === 0 && (
                    <EmptyState hint="Nothing on the journey yet — open a change request to get one firing.">
                        <Link
                            href="#new-repository"
                            className="rounded-md bg-ember px-4 py-2 text-xs font-medium text-kiln-bg hover:bg-ember-bright"
                        >
                            Create a repository
                        </Link>
                    </EmptyState>
                )}
                <ol className="space-y-1 border-l border-kiln-border pl-5">
                    {journey.map((event) => (
                        <li key={event.id} className="relative py-1">
                            <span className="absolute -left-[23px] top-3 h-1.5 w-1.5 rounded-full bg-ember" />
                            <p className="text-sm text-kiln-dim">
                                <span className="font-mono text-xs text-ember-bright">
                                    {KIND_LABELS[event.kind] ?? event.kind}
                                </span>{' '}
                                {event.summary}
                            </p>
                            <p className="font-mono text-xs text-kiln-muted">
                                {event.repository.name}
                                {event.actor?.name ? ` · ${event.actor.name}` : ''} ·{' '}
                                {new Date(event.created_at).toLocaleString()}
                            </p>
                        </li>
                    ))}
                </ol>
            </section>

            <section id="new-repository" className="mt-10 rounded-lg border border-kiln-border p-5">
                <h2 className="mb-4 font-mono text-xs uppercase tracking-wider text-kiln-muted">New repository</h2>
                <Form action="/repositories" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <div className="flex gap-3">
                                <FormField
                                    name="name"
                                    label="Name"
                                    placeholder="repository-name"
                                    className="flex-1"
                                    error={errors.name}
                                />
                                <FormField
                                    name="description"
                                    label="Description (optional)"
                                    placeholder="what this repository is for"
                                    className="flex-1"
                                />
                            </div>
                            <FormField
                                as="textarea"
                                name="commands"
                                label="Build commands"
                                rows={3}
                                placeholder={'One build command per line, e.g.\nmake build\nmake test'}
                                hint="Each line runs on every commit; the first failure fails the firing."
                                error={errors.commands}
                            />
                            <FormField
                                name="import_url"
                                label="Import from a URL (optional)"
                                placeholder="https://github.com/owner/repo"
                                error={errors.import_url}
                            />
                            <fieldset className="rounded-md border border-kiln-border p-3">
                                <legend className="px-1 font-mono text-xs text-kiln-muted">Mirror (optional)</legend>
                                <div className="flex gap-3">
                                    <FormField
                                        as="select"
                                        name="mirror_forge"
                                        label="Forge"
                                        className="[&>label]:sr-only"
                                    >
                                        <option value="">no mirror</option>
                                        <option value="github">GitHub</option>
                                        <option value="gitlab">GitLab</option>
                                        <option value="bitbucket">Bitbucket</option>
                                        <option value="gitea">Gitea</option>
                                    </FormField>
                                    <FormField
                                        name="mirror_remote"
                                        label="Remote"
                                        placeholder="owner/repo"
                                        className="flex-1 [&>label]:sr-only"
                                    />
                                    <FormField
                                        name="mirror_token"
                                        type="password"
                                        label="Access token"
                                        placeholder="Access token"
                                        className="flex-1 [&>label]:sr-only"
                                    />
                                    <FormField
                                        name="mirror_branch"
                                        label="Branch (defaults to the trunk)"
                                        placeholder="Branch (defaults to the trunk)"
                                        className="flex-1 [&>label]:sr-only"
                                    />
                                </div>
                            </fieldset>
                            <Button type="submit" processing={processing}>
                                Create repository
                            </Button>
                        </>
                    )}
                </Form>
            </section>

            <section className="mt-10">
                <h2 className="mb-4 font-mono text-xs uppercase tracking-wider text-kiln-muted">Repositories</h2>
                {repositories.length === 0 && <EmptyState hint="No repositories yet — create one above." />}
                <ul className="space-y-2">
                    {repositories.map((repository) => (
                        <li key={repository.id}>
                            <Link
                                href={`/repositories/${repository.id}`}
                                className="block rounded-md border border-kiln-border px-4 py-3 hover:border-ember"
                            >
                                <span className="font-mono text-sm text-ember-bright">{repository.name}</span>
                                {repository.description && (
                                    <span className="ml-3 text-sm text-kiln-dim">{repository.description}</span>
                                )}
                            </Link>
                        </li>
                    ))}
                </ul>
            </section>
        </div>
    );
}
