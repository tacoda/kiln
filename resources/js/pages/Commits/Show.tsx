import { Link } from '@inertiajs/react';

import { DiffView, type DiffFile } from '../../components/diff_view';

type Commit = {
    sha: string;
    parents: string[];
    author: string;
    email: string;
    author_date: string;
    committer: string;
    committer_email: string;
    committer_date: string;
    subject: string;
    body: string;
};

type Trace = {
    linked: boolean;
    role?: string;
    change_request?: {
        id: number;
        number: number;
        title: string;
        state: string;
        merged_at: string | null;
        url: string;
    };
    firing?: { id: number; status: string; url: string } | null;
    approvals?: { id: number; sha: string | null; created_at: string; person: { name: string } | null }[];
    agent_runs?: { id: number; model: string; status: string; started_at: string | null; url: string }[];
};

type Props = {
    repository: { id: number; name: string };
    commit: Commit;
    diff: DiffFile[];
    is_merge: boolean;
    trace: Trace;
};

export default function Show({ repository, commit, diff, is_merge, trace }: Props) {
    const approvals = trace.approvals ?? [];
    const agentRuns = trace.agent_runs ?? [];

    return (
        <div className="mx-auto max-w-3xl">
            <Link
                href={`/repositories/${repository.id}?tab=code`}
                className="font-mono text-xs text-kiln-muted hover:text-kiln-text"
            >
                ← {repository.name}
            </Link>

            <h1 className="mt-2 font-mono text-xl text-ember-bright">{commit.subject}</h1>

            <dl className="mt-3 space-y-1 font-mono text-xs text-kiln-muted">
                <div className="flex gap-2">
                    <dt className="w-24 text-kiln-muted">commit</dt>
                    <dd className="text-kiln-text">{commit.sha}</dd>
                </div>
                <div className="flex gap-2">
                    <dt className="w-24 text-kiln-muted">parents</dt>
                    <dd>
                        {commit.parents.length === 0 ? (
                            <span>none (root commit)</span>
                        ) : (
                            commit.parents.map((parent) => (
                                <Link
                                    key={parent}
                                    href={`/repositories/${repository.id}/commit/${parent}`}
                                    className="mr-2 text-ember-bright hover:underline"
                                >
                                    {parent.slice(0, 7)}
                                </Link>
                            ))
                        )}
                    </dd>
                </div>
                <div className="flex gap-2">
                    <dt className="w-24 text-kiln-muted">author</dt>
                    <dd>
                        {commit.author} &lt;{commit.email}&gt; · {new Date(commit.author_date).toLocaleString()}
                    </dd>
                </div>
                <div className="flex gap-2">
                    <dt className="w-24 text-kiln-muted">committer</dt>
                    <dd>
                        {commit.committer} &lt;{commit.committer_email}&gt; ·{' '}
                        {new Date(commit.committer_date).toLocaleString()}
                    </dd>
                </div>
            </dl>

            {commit.body && (
                <pre className="mt-3 whitespace-pre-wrap rounded-lg border border-kiln-border bg-kiln-surface p-3 font-mono text-xs text-kiln-dim">
                    {commit.body}
                </pre>
            )}

            <section className="mt-6" aria-label="trace">
                <h3 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">trace</h3>
                {trace.linked && trace.change_request ? (
                    <div className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                        <p className="text-sm text-kiln-text">
                            Landed by change request{' '}
                            <Link
                                href={trace.change_request.url}
                                className="font-mono text-ember-bright hover:underline focus-visible:outline-2 focus-visible:outline-ember"
                            >
                                #{trace.change_request.number} {trace.change_request.title}
                            </Link>{' '}
                            <span className="ml-1 rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-ember-bright">
                                {trace.change_request.state}
                            </span>
                        </p>
                        <p className="mt-1 font-mono text-xs text-kiln-muted">
                            <Link
                                href={trace.change_request.url}
                                className="text-kiln-dim underline-offset-2 hover:text-ember-bright hover:underline"
                            >
                                discussion and case file
                            </Link>
                            {trace.firing && (
                                <>
                                    {' · decided on firing '}
                                    <Link
                                        href={trace.firing.url}
                                        className="text-ember-bright hover:underline focus-visible:outline-2 focus-visible:outline-ember"
                                    >
                                        #{trace.firing.id}
                                    </Link>{' '}
                                    ({trace.firing.status})
                                </>
                            )}
                        </p>
                        {approvals.length > 0 && (
                            <ul className="mt-2 space-y-1 text-sm text-kiln-dim">
                                {approvals.map((approval) => (
                                    <li key={approval.id}>
                                        ✓ {approval.person?.name ?? 'a reviewer'} approved
                                        {approval.sha ? ` at ${approval.sha.slice(0, 7)}` : ''}
                                        <span className="ml-1 font-mono text-xs text-kiln-muted">
                                            {new Date(approval.created_at).toLocaleString()}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                        {agentRuns.length > 0 && (
                            <ul className="mt-2 space-y-1 text-sm text-kiln-dim">
                                {agentRuns.map((run) => (
                                    <li key={run.id}>
                                        agent session{' '}
                                        <Link
                                            href={run.url}
                                            className="font-mono text-ember-bright hover:underline focus-visible:outline-2 focus-visible:outline-ember"
                                        >
                                            #{run.id}
                                        </Link>{' '}
                                        {run.model} · {run.status}
                                    </li>
                                ))}
                            </ul>
                        )}
                    </div>
                ) : (
                    <p className="rounded-lg border border-kiln-border bg-kiln-surface p-4 font-mono text-xs text-kiln-muted">
                        This commit is not from a landed change request — it is an initial, imported, or direct commit,
                        so the metadata above is the whole record.
                    </p>
                )}
            </section>

            <section className="mt-8">
                <h3 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">
                    diff against {is_merge ? 'first parent' : commit.parents.length === 0 ? 'the empty tree' : 'parent'}
                </h3>
                {diff.length === 0 ? (
                    <p className="rounded-lg border border-kiln-border bg-kiln-surface p-4 font-mono text-xs text-kiln-muted">
                        no changes.
                    </p>
                ) : (
                    <DiffView diff={diff} />
                )}
            </section>
        </div>
    );
}
