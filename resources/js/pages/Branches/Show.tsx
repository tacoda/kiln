import { Form, Link } from '@inertiajs/react';

import { CopyBox } from '../../components/copy_box';
import { EmptyState } from '../../components/empty_state';
import { StatusBadge } from '../../components/status_badge';

type Commit = { sha: string; subject: string; author: string; email: string; date: string };
type RefFile = { path: string; size: number | null };
type DiffLine = { kind: string; text: string; number: number | null };
type DiffFile = { path: string; lines: DiffLine[] };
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
    files: RefFile[];
    diff: DiffFile[];
    runs: Run[];
    change_requests: ChangeRequest[];
    clone_url: string;
};

const lineClass = (kind: string) =>
    kind === 'add'
        ? 'bg-emerald-950/50 text-emerald-200'
        : kind === 'del'
          ? 'bg-rose-950/50 text-rose-200'
          : kind === 'hunk'
            ? 'text-kiln-muted'
            : 'text-kiln-dim';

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
                <h1 className="font-mono text-2xl text-amber-400">{branch}</h1>
                {is_default && (
                    <span className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-xs text-amber-300">default</span>
                )}
            </div>

            {head_commit && (
                <p className="mt-1 font-mono text-xs text-zinc-500">
                    {head_commit.sha.slice(0, 7)} {head_commit.subject} — {head_commit.author} ·{' '}
                    {new Date(head_commit.date).toLocaleString()}
                </p>
            )}

            <p className="mt-1 font-mono text-xs text-zinc-500">
                {ahead} ahead · {behind} behind {defaultBranch}
            </p>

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
                                <input
                                    name="title"
                                    placeholder={`Open a change request from ${branch}`}
                                    className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-1.5 text-sm"
                                />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-md bg-amber-500 px-3 py-1.5 text-xs font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                                >
                                    open CR
                                </button>
                                {errors.title && <p className="w-full text-xs text-red-400">{errors.title}</p>}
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
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded-md border border-zinc-700 px-3 py-1.5 font-mono text-xs text-zinc-300 hover:border-red-500 hover:text-red-400 disabled:opacity-40"
                                    >
                                        delete branch
                                    </button>
                                    {errors.confirm_ahead && (
                                        <p className="text-xs text-red-400">{errors.confirm_ahead}</p>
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
                                <span className="font-mono text-xs text-zinc-600">{commit.sha.slice(0, 7)}</span>
                                <span className="text-zinc-200">{commit.subject}</span>
                                <span className="font-mono text-xs text-zinc-500">{commit.author}</span>
                                <span className="font-mono text-xs text-zinc-600">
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
                            <li key={file.path} className="flex items-center gap-3 font-mono text-xs text-zinc-300">
                                <span>{file.path}</span>
                                {file.size != null && <span className="text-zinc-600">{file.size} B</span>}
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
                    <div className="space-y-4">
                        {diff.map((file) => (
                            <section key={file.path} className="overflow-hidden rounded-lg border border-kiln-border">
                                <h4 className="border-b border-kiln-border bg-kiln-surface px-4 py-2 font-mono text-xs text-amber-300">
                                    {file.path}
                                </h4>
                                <pre className="overflow-x-auto bg-kiln-bg p-0 font-mono text-xs leading-5">
                                    {file.lines.map((line, index) => (
                                        <div key={index} className={`px-4 whitespace-pre ${lineClass(line.kind)}`}>
                                            {line.text}
                                        </div>
                                    ))}
                                </pre>
                            </section>
                        ))}
                    </div>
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
                                <Link href={`/builds/${run.id}`} className="font-mono text-amber-300 hover:underline">
                                    run #{run.id}
                                </Link>
                                <span className="font-mono text-xs text-zinc-600">{run.sha.slice(0, 7)}</span>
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
                                    className="text-zinc-300 hover:underline"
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
