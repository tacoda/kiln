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

type Props = {
    repository: { id: number; name: string };
    commit: Commit;
    diff: DiffFile[];
    is_merge: boolean;
};

export default function Show({ repository, commit, diff, is_merge }: Props) {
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
