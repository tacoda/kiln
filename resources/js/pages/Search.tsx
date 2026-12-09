import { Link } from '@inertiajs/react';

import { KilnMark } from '../components/kiln_mark';

type SessionHit = {
    agent_run_id: number;
    prompt: string;
    excerpt: string;
    repository: string;
};

type LogHit = {
    build_id: number;
    name: string;
    excerpt: string;
    repository: string;
};

type Props = {
    q: string | null;
    session_hits: SessionHit[];
    log_hits: LogHit[];
};

export default function Search({ q, session_hits, log_hits }: Props) {
    const asked = (q ?? '').trim().length > 0;

    return (
        <main className="mx-auto min-h-screen max-w-4xl bg-kiln-bg px-6 py-10 text-kiln-text">
            <h1 className="flex items-center gap-2 font-mono text-xl text-amber-400">
                <KilnMark className="h-6 w-6 text-amber-500" />
                search the logs
            </h1>

            <form action="/search" method="get" className="mt-4 flex gap-2">
                <input
                    name="q"
                    defaultValue={q ?? ''}
                    placeholder="which agent touched src/models?"
                    className="flex-1 rounded border border-kiln-border bg-kiln-surface2 px-3 py-1.5 font-mono text-sm"
                />
                <button
                    type="submit"
                    className="rounded-md bg-ember px-4 py-1.5 font-mono text-xs font-medium text-white hover:bg-ember-bright"
                >
                    Search
                </button>
            </form>

            {asked && session_hits.length === 0 && log_hits.length === 0 && (
                <p className="mt-8 font-mono text-xs text-kiln-muted">nothing in the logs matches.</p>
            )}

            {session_hits.length > 0 && (
                <section className="mt-6">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">sessions</h2>
                    <ul className="mt-2 space-y-2">
                        {session_hits.map((hit, index) => (
                            <li
                                key={`${hit.agent_run_id}-${index}`}
                                className="rounded-lg border border-kiln-border bg-kiln-surface p-3"
                            >
                                <div className="flex items-center justify-between gap-3">
                                    <Link
                                        href={`/agent-runs/${hit.agent_run_id}`}
                                        className="font-mono text-xs text-amber-300 hover:underline"
                                    >
                                        session #{hit.agent_run_id}
                                    </Link>
                                    <span className="font-mono text-xs text-kiln-muted">{hit.repository}</span>
                                </div>
                                <p className="mt-1 truncate font-mono text-xs text-kiln-dim">{hit.prompt}</p>
                                <p className="mt-1 font-mono text-xs text-kiln-muted">{hit.excerpt}</p>
                            </li>
                        ))}
                    </ul>
                </section>
            )}

            {log_hits.length > 0 && (
                <section className="mt-6">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">firing logs</h2>
                    <ul className="mt-2 space-y-2">
                        {log_hits.map((hit, index) => (
                            <li
                                key={`${hit.build_id}-${index}`}
                                className="rounded-lg border border-kiln-border bg-kiln-surface p-3"
                            >
                                <div className="flex items-center justify-between gap-3">
                                    <Link
                                        href={`/builds/${hit.build_id}`}
                                        className="font-mono text-xs text-amber-300 hover:underline"
                                    >
                                        run #{hit.build_id} · {hit.name}
                                    </Link>
                                    <span className="font-mono text-xs text-kiln-muted">{hit.repository}</span>
                                </div>
                                <p className="mt-1 font-mono text-xs text-kiln-muted">{hit.excerpt}</p>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
        </main>
    );
}
