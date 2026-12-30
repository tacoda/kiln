import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/button';
import { CopyBox } from '../../components/copy_box';
import { DiffView } from '../../components/diff_view';
import { EmptyState } from '../../components/empty_state';
import { FormField } from '../../components/form_field';
import { StatusBadge } from '../../components/status_badge';

type Commit = { sha: string; subject: string; author: string; email: string; date: string };
type RefFile = { path: string; size: number | null };
type DiffFile = { path: string; lines: { kind: string; text: string; number: number | null }[] };
type Run = { id: number; branch: string; sha: string; status: string; trigger: string };
type ChangeRequest = { id: number; number: number; title: string; state: string };

type Props = {
    repository: { id: number; name: string };
    branch: string;
    is_default: boolean;
    default: string;
    can_write: boolean;
    head_commit: Commit | null;
    ahead: number;
    behind: number;
    commits: Commit[];
    recent_commits: Commit[];
    files: RefFile[];
    diff: DiffFile[];
    runs: Run[];
    change_requests: ChangeRequest[];
    clone_url: string;
};

export default function Show({
    repository,
    branch,
    is_default,
    default: defaultBranch,
    can_write,
    head_commit,
    ahead,
    behind,
    commits,
    recent_commits,
    files,
    diff,
    runs,
    change_requests,
    clone_url,
}: Props) {
    const branchUrl = `/repositories/${repository.id}/branches/${encodeURIComponent(branch)}`;

    return (
        <div className="mx-auto max-w-3xl">
            <Link
                href={`/repositories/${repository.id}?tab=branches`}
                className="font-mono text-xs text-kiln-muted hover:text-kiln-text"
            >
                ← {repository.name} · branches
            </Link>

            <div className="mt-2 flex items-center gap-2">
                <h1 className="font-mono text-2xl text-ember-bright">{branch}</h1>
                {is_default && (
                    <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-ember-bright">
                        default
                    </span>
                )}
            </div>

            {head_commit && (
                <p className="mt-1 font-mono text-xs text-kiln-muted">
                    {head_commit.sha.slice(0, 7)} {head_commit.subject} — {head_commit.author} ·{' '}
                    {new Date(head_commit.date).toLocaleString()}
                </p>
            )}

            <p className="mt-1 font-mono text-xs text-kiln-muted">
                {ahead} ahead · {behind} behind {defaultBranch}
            </p>

            <div className="mt-2 flex flex-wrap gap-2 font-mono text-xs">
                <Link
                    href={`/repositories/${repository.id}/code?ref=${encodeURIComponent(branch)}`}
                    className="rounded border border-kiln-border px-1.5 py-0.5 text-kiln-dim hover:border-ember hover:text-ember-bright"
                >
                    browse code at this branch
                </Link>
                <Link
                    href={`/repositories/${repository.id}/commits/${encodeURIComponent(branch)}`}
                    className="rounded border border-kiln-border px-1.5 py-0.5 text-kiln-dim hover:border-ember hover:text-ember-bright"
                >
                    all commits
                </Link>
            </div>

            <div className="mt-4 space-y-2">
                <CopyBox label="Fetch this branch" value={`git fetch ${clone_url} ${branch}`} />
                <CopyBox label="Check it out" value={`git checkout ${branch}`} />
            </div>

            {can_write && (
                <div className="mt-4 flex flex-col gap-3 sm:flex-row">
                    <Form
                        action={`/repositories/${repository.id}/branch-change-requests`}
                        method="post"
                        className="flex flex-1 gap-2"
                    >
                        {({ processing, errors }) => (
                            <>
                                <input type="hidden" name="branch" value={branch} />
                                <input type="hidden" name="branch" value={branch} />
                                <input type="hidden" name="base_branch" value={defaultBranch} />
                                <FormField
                                    name="title"
                                    label="change request title"
                                    placeholder={`Open a change request from ${branch}`}
                                    className="flex-1"
                                />
                                <Button type="submit" processing={processing}>
                                    open CR
                                </Button>
                                {errors.title && <p className="w-full text-xs text-kiln-danger">{errors.title}</p>}
                            </>
                        )}
                    </Form>

                    {!is_default && (
                        <Form action={branchUrl} method="delete" className="flex items-end gap-2">
                            {({ processing, errors }) => (
                                <>
                                    {ahead > 0 && (
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                {ahead} unmerged commit(s) will be lost — type {ahead} to confirm
                                            </span>
                                            <input
                                                name="confirm_ahead"
                                                placeholder={String(ahead)}
                                                className="mt-1 w-24 rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                            />
                                        </label>
                                    )}
                                    <Button type="submit" variant="danger" processing={processing}>
                                        delete branch
                                    </Button>
                                    {errors.confirm_ahead && (
                                        <p className="text-xs text-kiln-danger">{errors.confirm_ahead}</p>
                                    )}
                                </>
                            )}
                        </Form>
                    )}
                </div>
            )}

            <section className="mt-8">
                <h3 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">
                    commits not in {defaultBranch}
                </h3>
                {commits.length === 0 ? (
                    <EmptyState hint={`No commits ahead of ${defaultBranch} yet.`} />
                ) : (
                    <ul className="space-y-1">
                        {commits.map((commit) => (
                            <li key={commit.sha} className="flex items-center gap-3 text-sm">
                                <Link
                                    href={`/repositories/${repository.id}/commit/${commit.sha}`}
                                    className="font-mono text-xs text-ember-bright hover:underline"
                                >
                                    {commit.sha.slice(0, 7)}
                                </Link>
                                <span className="text-kiln-text">{commit.subject}</span>
                                <span className="font-mono text-xs text-kiln-muted">{commit.author}</span>
                                <span className="font-mono text-xs text-kiln-muted">
                                    {new Date(commit.date).toLocaleString()}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </section>

            <section className="mt-8">
                <h3 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">
                    recent commits on {branch}
                </h3>
                {recent_commits.length === 0 ? (
                    <EmptyState hint="No commits on this branch yet." />
                ) : (
                    <ul className="space-y-1">
                        {recent_commits.map((commit) => (
                            <li key={commit.sha} className="flex items-center gap-3 text-sm">
                                <Link
                                    href={`/repositories/${repository.id}/commit/${commit.sha}`}
                                    className="font-mono text-xs text-ember-bright hover:underline"
                                >
                                    {commit.sha.slice(0, 7)}
                                </Link>
                                <span className="text-kiln-text">{commit.subject}</span>
                                <span className="font-mono text-xs text-kiln-muted">{commit.author}</span>
                                <span className="font-mono text-xs text-kiln-muted" title={commit.date}>
                                    {new Date(commit.date).toLocaleString()}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </section>

            <section className="mt-8">
                <h3 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">
                    files at {branch.slice(0, 12)}
                </h3>
                {files.length === 0 ? (
                    <EmptyState hint="No files at this ref." />
                ) : (
                    <ul className="space-y-1">
                        {files.map((file) => (
                            <li key={file.path} className="flex items-center gap-3 font-mono text-xs text-kiln-dim">
                                <span>{file.path}</span>
                                {file.size != null && <span className="text-kiln-muted">{file.size} B</span>}
                            </li>
                        ))}
                    </ul>
                )}
            </section>

            <section className="mt-8">
                <h3 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">
                    diff against {defaultBranch}
                </h3>
                {diff.length === 0 ? (
                    <p className="rounded-lg border border-kiln-border bg-kiln-surface p-4 font-mono text-xs text-kiln-muted">
                        nothing changed against {defaultBranch}.
                    </p>
                ) : (
                    <DiffView diff={diff} />
                )}
            </section>

            <section className="mt-8">
                <h3 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">runs on this branch</h3>
                {runs.length === 0 ? (
                    <EmptyState hint="No runs on this branch yet — push or fire a workflow." />
                ) : (
                    <ul className="space-y-1">
                        {runs.map((run) => (
                            <li key={run.id} className="flex items-center gap-3 text-sm">
                                <Link
                                    href={`/builds/${run.id}`}
                                    className="font-mono text-ember-bright hover:underline"
                                >
                                    run #{run.id}
                                </Link>
                                <span className="font-mono text-xs text-kiln-muted">{run.sha.slice(0, 7)}</span>
                                <StatusBadge status={run.status} />
                            </li>
                        ))}
                    </ul>
                )}
            </section>

            <section className="mt-8">
                <h3 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">change requests</h3>
                {change_requests.length === 0 ? (
                    <EmptyState hint="No change requests on this branch — open one above." />
                ) : (
                    <ul className="space-y-1">
                        {change_requests.map((change_request) => (
                            <li key={change_request.id} className="flex items-center gap-2 text-sm">
                                <Link
                                    href={`/change-requests/${change_request.id}`}
                                    className="text-kiln-dim hover:underline"
                                >
                                    #{change_request.number} {change_request.title}
                                </Link>
                                <StatusBadge status={change_request.state} />
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </div>
    );
}
