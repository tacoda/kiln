import { Link } from '@inertiajs/react';

import { KilnMark } from '../../components/kiln_mark';
import { StatusBadge } from '../../components/status_badge';

type Session = {
    id: number;
    prompt: string;
    status: string;
    provider: string;
    model: string;
    input_tokens: number;
    output_tokens: number;
    repository: { id: number; name: string };
    build: { id: number } | null;
    change_request: { id: number; number: number; title: string } | null;
    user: { name: string };
    started_at: string | null;
};

type Props = {
    sessions: Session[];
    repository_id: number | null;
    status: string | null;
};

const FILTERS = ['all', 'running', 'succeeded', 'failed'] as const;

export default function Index({ sessions, repository_id, status }: Props) {
    const active = status ?? 'all';

    return (
        <main className="mx-auto min-h-screen max-w-4xl bg-kiln-bg px-6 py-10 text-kiln-text">
            <h1 className="flex items-center gap-2 font-mono text-xl text-amber-400">
                <KilnMark className="h-6 w-6 text-amber-500" />
                sessions
            </h1>
            <p className="mt-1 text-sm text-kiln-dim">
                Every agent session in your repositories — the log house&apos;s archive, newest first.
            </p>

            <nav className="mt-4 flex gap-1 border-b border-kiln-border font-mono text-xs">
                {FILTERS.map((filter) => {
                    const query =
                        filter === 'all'
                            ? repository_id
                                ? `?repository_id=${repository_id}`
                                : ''
                            : repository_id
                              ? `?repository_id=${repository_id}&status=${filter}`
                              : `?status=${filter}`;

                    return (
                        <Link
                            key={filter}
                            href={`/sessions${query}`}
                            className={`-mb-px border-b-2 px-3 py-2 ${
                                active === filter
                                    ? 'border-amber-500 text-amber-300'
                                    : 'border-transparent text-kiln-muted hover:text-kiln-text'
                            }`}
                        >
                            {filter}
                        </Link>
                    );
                })}
            </nav>

            {sessions.length === 0 ? (
                <p className="mt-8 font-mono text-xs text-kiln-muted">
                    No sessions yet — hand a change request or a firing to an agent.
                </p>
            ) : (
                <ul className="mt-5 space-y-2">
                    {sessions.map((session) => (
                        <li key={session.id} className="rounded-lg border border-kiln-border bg-kiln-surface p-3">
                            <div className="flex items-center justify-between gap-3">
                                <Link
                                    href={`/agent-runs/${session.id}`}
                                    className="truncate text-sm text-kiln-text hover:text-amber-300"
                                >
                                    session #{session.id}
                                </Link>
                                <StatusBadge status={session.status} />
                            </div>
                            <p className="mt-1 truncate font-mono text-xs text-kiln-dim">{session.prompt}</p>
                            <div className="mt-2 flex flex-wrap items-center gap-3 font-mono text-xs text-kiln-muted">
                                <Link href={`/repositories/${session.repository.id}`} className="hover:text-amber-300">
                                    {session.repository.name}
                                </Link>
                                {session.build && (
                                    <Link href={`/builds/${session.build.id}`} className="hover:text-amber-300">
                                        run #{session.build.id}
                                    </Link>
                                )}
                                {session.change_request && (
                                    <Link
                                        href={`/change-requests/${session.change_request.id}`}
                                        className="hover:text-amber-300"
                                    >
                                        #{session.change_request.number} {session.change_request.title}
                                    </Link>
                                )}
                                <span>
                                    {session.input_tokens + session.output_tokens} tokens
                                </span>
                                <span>{session.user.name}</span>
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </main>
    );
}
