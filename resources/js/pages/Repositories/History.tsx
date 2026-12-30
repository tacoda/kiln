import { Link, router } from '@inertiajs/react';

import { EmptyState } from '../../components/empty_state';
import { kindLabel } from '../../components/kind_labels';
import { RepositoryTabs } from '../../components/repository_tabs';

type HistoryEvent = {
    id: number;
    kind: string;
    group: string;
    summary: string;
    actor: { id: number; name: string } | null;
    created_at: string;
    links: {
        change_request: { id: number; href: string } | null;
        build: { id: number; href: string } | null;
        agent_run: { id: number; href: string } | null;
        issue: { id: number; href: string } | null;
    };
};

type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
    links: { url: string | null; label: string; page: number | null; active: boolean }[];
};

type Props = {
    repository: { id: number; name: string; description: string | null };
    events: Paginator<HistoryEvent>;
    kind_groups: { key: string; label: string }[];
    actors: { id: number | string; name: string }[];
    filters: { kind: string | null; actor: string | null };
};

/// One URL for the history page with the given filters applied, so the
/// filter controls and the pagination links all keep the same state.
function historyUrl(repositoryId: number, kind: string | null, actor: string | null, page?: number) {
    const params = new URLSearchParams();
    if (kind) params.set('kind', kind);
    if (actor) params.set('actor', actor);
    if (page && page > 1) params.set('page', String(page));
    const query = params.toString();
    return `/repositories/${repositoryId}/history${query ? `?${query}` : ''}`;
}

export default function History({ repository, events, kind_groups, actors, filters }: Props) {
    const filtered = filters.kind !== null || filters.actor !== null;

    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="font-mono text-2xl text-ember-bright">
                <Link href={`/repositories/${repository.id}`} className="hover:underline">
                    {repository.name}
                </Link>{' '}
                · history
            </h1>
            {repository.description && <p className="mt-1 text-sm text-kiln-dim">{repository.description}</p>}

            <RepositoryTabs repositoryId={repository.id} active="history" className="mt-8" />

            <section className="py-5">
                <div className="mb-4 flex flex-wrap items-center gap-2">
                    <Link
                        href={historyUrl(repository.id, null, filters.actor)}
                        className={`rounded-md border px-2 py-1 font-mono text-xs ${
                            filters.kind === null
                                ? 'border-ember text-ember-bright'
                                : 'border-kiln-border text-kiln-muted hover:text-kiln-text'
                        }`}
                    >
                        all
                    </Link>
                    {kind_groups.map((group) => (
                        <Link
                            key={group.key}
                            href={historyUrl(repository.id, group.key, filters.actor)}
                            className={`rounded-md border px-2 py-1 font-mono text-xs ${
                                filters.kind === group.key
                                    ? 'border-ember text-ember-bright'
                                    : 'border-kiln-border text-kiln-muted hover:text-kiln-text'
                            }`}
                        >
                            {group.label}
                        </Link>
                    ))}
                    <select
                        aria-label="filter by actor"
                        value={filters.actor ?? ''}
                        onChange={(event) =>
                            router.get(
                                historyUrl(repository.id, filters.kind, event.target.value || null),
                                {},
                                { preserveState: true },
                            )
                        }
                        className="ml-auto rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                    >
                        <option value="">every actor</option>
                        {actors.map((actor) => (
                            <option key={actor.id} value={String(actor.id)}>
                                {actor.name}
                            </option>
                        ))}
                    </select>
                    {filtered && (
                        <Link
                            href={historyUrl(repository.id, null, null)}
                            className="font-mono text-xs text-ember-bright hover:underline"
                        >
                            clear
                        </Link>
                    )}
                </div>

                {events.data.length === 0 ? (
                    <EmptyState
                        hint={
                            filtered
                                ? 'Nothing matches this filter — clear it to see the whole history.'
                                : 'No events yet — open a change request, run a workflow, or add a member.'
                        }
                    />
                ) : (
                    <ul className="space-y-1">
                        {events.data.map((event) => (
                            <li
                                key={event.id}
                                className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-md border border-kiln-border px-3 py-2"
                            >
                                <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-ember-bright">
                                    {kindLabel(event.kind)}
                                </span>
                                <span className="text-sm text-kiln-dim">{event.summary}</span>
                                <span className="ml-auto font-mono text-xs text-kiln-muted">
                                    {event.actor ? event.actor.name : 'system'}
                                </span>
                                <span className="font-mono text-xs text-kiln-muted">
                                    {new Date(event.created_at).toLocaleString()}
                                </span>
                                {event.links.change_request && (
                                    <Link
                                        href={event.links.change_request.href}
                                        className="font-mono text-xs text-ember-bright hover:underline"
                                    >
                                        change #{event.links.change_request.id}
                                    </Link>
                                )}
                                {event.links.build && (
                                    <Link
                                        href={event.links.build.href}
                                        className="font-mono text-xs text-ember-bright hover:underline"
                                    >
                                        run #{event.links.build.id}
                                    </Link>
                                )}
                                {event.links.agent_run && (
                                    <Link
                                        href={event.links.agent_run.href}
                                        className="font-mono text-xs text-ember-bright hover:underline"
                                    >
                                        session #{event.links.agent_run.id}
                                    </Link>
                                )}
                                {event.links.issue && (
                                    <Link
                                        href={event.links.issue.href}
                                        className="font-mono text-xs text-ember-bright hover:underline"
                                    >
                                        issue #{event.links.issue.id}
                                    </Link>
                                )}
                            </li>
                        ))}
                    </ul>
                )}

                {events.last_page > 1 && (
                    <nav className="mt-4 flex flex-wrap items-center gap-1" aria-label="history pages">
                        {events.links.map((link, index) =>
                            link.url === null ? (
                                <span key={index} className="px-2 py-1 font-mono text-xs text-kiln-muted">
                                    {link.label}
                                </span>
                            ) : (
                                <Link
                                    key={index}
                                    href={link.url}
                                    className={`px-2 py-1 font-mono text-xs ${
                                        link.active
                                            ? 'border-b-2 border-ember text-ember-bright'
                                            : 'text-kiln-muted hover:text-kiln-text'
                                    }`}
                                >
                                    {link.label}
                                </Link>
                            ),
                        )}
                    </nav>
                )}
            </section>
        </div>
    );
}
