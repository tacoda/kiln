import { Link } from '@inertiajs/react';

import { Button } from '../components/button';
import { FormField } from '../components/form_field';
import { KilnMark } from '../components/kiln_mark';

type Excerpt = {
    excerpt_before: string;
    excerpt_match: string;
    excerpt_after: string;
};

type SessionHit = Excerpt & {
    agent_run_id: number;
    prompt: string;
    repository: string;
};

type LogHit = Excerpt & {
    build_id: number;
    name: string;
    repository: string;
};

type ConsoleHit = Excerpt & {
    console_run_id: number;
    change_request_id: number;
    command: string;
    repository: string;
};

type PageBlock = {
    page: number;
    per_page: number;
    total: number;
    prev: string | null;
    next: string | null;
};

type Props = {
    q: string | null;
    filters: { repository: string | null; type: string };
    counts: { sessions: number; logs: number; console: number };
    pagination: { sessions: PageBlock; logs: PageBlock; console: PageBlock };
    repositories: { id: number; name: string }[];
    session_hits: SessionHit[];
    log_hits: LogHit[];
    console_hits: ConsoleHit[];
};

const TYPES = [
    { key: 'all', label: 'all' },
    { key: 'sessions', label: 'sessions' },
    { key: 'logs', label: 'logs' },
    { key: 'console', label: 'console' },
];

/// One URL for the search page with the given filters applied, so the filter
/// controls and the result links all keep the same state.
function searchUrl(q: string, repository: string | null, type: string, page?: number) {
    const params = new URLSearchParams();
    if (q.trim().length > 0) params.set('q', q);
    if (repository) params.set('repository', repository);
    if (type !== 'all') params.set('type', type);
    if (page && page > 1) params.set('page', String(page));
    const query = params.toString();
    return `/search${query ? `?${query}` : ''}`;
}

/// Next/prev links plus a "showing X of Y" note, so truncation is never
/// silent. The links carry the query and filters in the URL.
function Pagination({ block }: { block: PageBlock }) {
    if (block.total === 0) return null;

    const from = (block.page - 1) * block.per_page + 1;
    const to = Math.min(block.page * block.per_page, block.total);

    return (
        <div className="mt-3 flex flex-wrap items-center gap-3 font-mono text-xs text-kiln-muted">
            <span>
                showing {from}–{to} of {block.total}
            </span>
            {block.prev && (
                <Link href={block.prev} className="text-ember-bright hover:underline">
                    ← prev
                </Link>
            )}
            {block.next && (
                <Link href={block.next} className="text-ember-bright hover:underline">
                    next →
                </Link>
            )}
        </div>
    );
}

/// One excerpt around the first match: the match is its own text node so the
/// page can highlight it with <mark> without ever injecting markup.
function Excerpt({ before, match, after }: { before: string; match: string; after: string }) {
    return (
        <p className="mt-1 break-words font-mono text-xs text-kiln-muted">
            {before}
            <mark className="bg-ember/30 text-ember-bright">{match}</mark>
            {after}
        </p>
    );
}

export default function Search({
    q,
    filters,
    counts,
    pagination,
    repositories,
    session_hits,
    log_hits,
    console_hits,
}: Props) {
    const asked = q !== null && q.trim().length > 0;
    const filtered = filters.repository !== null || filters.type !== 'all';
    const noResults = asked && counts.sessions === 0 && counts.logs === 0 && counts.console === 0;

    return (
        <div className="mx-auto min-h-screen max-w-4xl bg-kiln-bg px-6 py-10 text-kiln-text">
            <h1 className="flex items-center gap-2 font-mono text-xl text-ember-bright">
                <KilnMark className="h-6 w-6 text-ember" />
                search the logs
            </h1>

            <form action="/search" method="get" className="mt-4 flex flex-wrap items-end gap-2">
                <FormField
                    name="q"
                    label="query"
                    defaultValue={q ?? ''}
                    placeholder="which agent touched src/models?"
                    className="min-w-0 flex-1"
                />
                <FormField
                    as="select"
                    name="repository"
                    label="repository"
                    defaultValue={filters.repository ?? ''}
                    className="min-w-0"
                >
                    <option value="">all repositories</option>
                    {repositories.map((repository) => (
                        <option key={repository.id} value={repository.name}>
                            {repository.name}
                        </option>
                    ))}
                </FormField>
                <FormField as="select" name="type" label="type" defaultValue={filters.type} className="min-w-0">
                    {TYPES.map((type) => (
                        <option key={type.key} value={type.key}>
                            {type.label}
                        </option>
                    ))}
                </FormField>
                <Button type="submit" className="px-4 py-2 text-xs">
                    Search
                </Button>
                {filtered && (
                    <Link
                        href={searchUrl(q ?? '', null, 'all')}
                        className="rounded-md border border-kiln-border px-3 py-2 font-mono text-xs text-kiln-muted hover:text-kiln-text"
                    >
                        clear filters
                    </Link>
                )}
            </form>

            {!asked && (
                <p className="mt-8 font-mono text-xs text-kiln-muted">
                    type a query above to search agent transcripts, run logs and console output.
                </p>
            )}

            {noResults && <p className="mt-8 font-mono text-xs text-kiln-muted">nothing in the logs matches.</p>}

            {session_hits.length > 0 && (
                <section className="mt-6">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                        sessions ({counts.sessions})
                    </h2>
                    <ul className="mt-2 space-y-2">
                        {session_hits.map((hit, index) => (
                            <li
                                key={`${hit.agent_run_id}-${index}`}
                                className="rounded-lg border border-kiln-border bg-kiln-surface p-3"
                            >
                                <div className="flex flex-wrap items-center justify-between gap-3">
                                    <Link
                                        href={`/agent-runs/${hit.agent_run_id}`}
                                        className="min-w-0 break-words font-mono text-xs text-ember-bright hover:underline"
                                    >
                                        session #{hit.agent_run_id}
                                    </Link>
                                    <span className="break-all font-mono text-xs text-kiln-muted">
                                        {hit.repository}
                                    </span>
                                </div>
                                <p className="mt-1 truncate font-mono text-xs text-kiln-dim">{hit.prompt}</p>
                                <Excerpt
                                    before={hit.excerpt_before}
                                    match={hit.excerpt_match}
                                    after={hit.excerpt_after}
                                />
                            </li>
                        ))}
                    </ul>
                    <Pagination block={pagination.sessions} />
                </section>
            )}

            {log_hits.length > 0 && (
                <section className="mt-6">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                        run logs ({counts.logs})
                    </h2>
                    <ul className="mt-2 space-y-2">
                        {log_hits.map((hit, index) => (
                            <li
                                key={`${hit.build_id}-${index}`}
                                className="rounded-lg border border-kiln-border bg-kiln-surface p-3"
                            >
                                <div className="flex flex-wrap items-center justify-between gap-3">
                                    <Link
                                        href={`/builds/${hit.build_id}`}
                                        className="min-w-0 break-words font-mono text-xs text-ember-bright hover:underline"
                                    >
                                        run #{hit.build_id} · {hit.name}
                                    </Link>
                                    <span className="break-all font-mono text-xs text-kiln-muted">
                                        {hit.repository}
                                    </span>
                                </div>
                                <Excerpt
                                    before={hit.excerpt_before}
                                    match={hit.excerpt_match}
                                    after={hit.excerpt_after}
                                />
                            </li>
                        ))}
                    </ul>
                    <Pagination block={pagination.logs} />
                </section>
            )}

            {console_hits.length > 0 && (
                <section className="mt-6">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                        console ({counts.console})
                    </h2>
                    <ul className="mt-2 space-y-2">
                        {console_hits.map((hit, index) => (
                            <li
                                key={`${hit.console_run_id}-${index}`}
                                className="rounded-lg border border-kiln-border bg-kiln-surface p-3"
                            >
                                <div className="flex flex-wrap items-center justify-between gap-3">
                                    <Link
                                        href={`/change-requests/${hit.change_request_id}`}
                                        className="min-w-0 break-words font-mono text-xs text-ember-bright hover:underline"
                                    >
                                        change request #{hit.change_request_id}
                                    </Link>
                                    <span className="break-all font-mono text-xs text-kiln-muted">
                                        {hit.repository}
                                    </span>
                                </div>
                                <p className="mt-1 truncate font-mono text-xs text-kiln-dim">{hit.command}</p>
                                <Excerpt
                                    before={hit.excerpt_before}
                                    match={hit.excerpt_match}
                                    after={hit.excerpt_after}
                                />
                            </li>
                        ))}
                    </ul>
                    <Pagination block={pagination.console} />
                </section>
            )}
        </div>
    );
}
