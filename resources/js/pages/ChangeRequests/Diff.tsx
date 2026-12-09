import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { KilnMark } from '../../components/kiln_mark';

type DiffLine = { kind: string; text: string; number: number | null };
type DiffFile = { path: string; lines: DiffLine[] };

type DiffComment = {
    id: number;
    path: string;
    line: number;
    body: string;
    user?: { name: string } | null;
};

type Props = {
    change_request: { id: number; number: number; title: string; head_branch: string; base_branch: string };
    repository: { name: string };
    files: DiffFile[];
    comments: DiffComment[];
    can_write: boolean;
};

const lineClass = (kind: string) =>
    kind === 'add'
        ? 'bg-emerald-950/50 text-emerald-200'
        : kind === 'del'
          ? 'bg-rose-950/50 text-rose-200'
          : kind === 'hunk'
            ? 'text-kiln-muted'
            : 'text-kiln-dim';

/// The diff: what this change touches, file by file, against the trunk.
export default function Diff({ change_request, repository, files, comments, can_write }: Props) {
    // The line a new note anchors to: the file and the new-side number.
    const [anchor, setAnchor] = useState<{ path: string; line: number } | null>(null);

    const commentsUnder = (path: string, line: number) =>
        comments.filter((comment) => comment.path === path && comment.line === line);
    return (
        <main className="mx-auto min-h-screen max-w-4xl bg-kiln-bg px-6 py-10 text-kiln-text">
            <Link
                href={`/change-requests/${change_request.id}`}
                className="font-mono text-xs text-kiln-muted hover:text-kiln-text"
            >
                ← #{change_request.number} {change_request.title}
            </Link>
            <div className="mt-2 flex items-baseline justify-between">
                <h1 className="flex items-center gap-2 font-mono text-xl text-amber-400">
                    <KilnMark className="h-6 w-6 text-amber-500" />
                    the diff
                </h1>
                <p className="font-mono text-xs text-kiln-muted">
                    {repository.name} · {change_request.base_branch} ← {change_request.head_branch} · {files.length}{' '}
                    {files.length === 1 ? 'file' : 'files'}
                </p>
            </div>

            {files.length === 0 ? (
                <p className="mt-6 rounded-lg border border-kiln-border bg-kiln-surface p-6 font-mono text-xs text-kiln-muted">
                    nothing changed yet — edit a file in the worktree.
                </p>
            ) : (
                <div className="mt-6 space-y-4">
                    {files.map((file) => (
                        <section key={file.path} className="overflow-hidden rounded-lg border border-kiln-border">
                            <h2 className="border-b border-kiln-border bg-kiln-surface px-4 py-2 font-mono text-xs text-amber-300">
                                {file.path}
                            </h2>
                            <pre className="overflow-x-auto bg-kiln-bg p-0 font-mono text-xs leading-5">
                                {file.lines.map((line, index) => (
                                    <div key={index}>
                                        <div
                                            onClick={() =>
                                                can_write &&
                                                line.number != null &&
                                                setAnchor({ path: file.path, line: line.number })
                                            }
                                            className={`px-4 whitespace-pre ${lineClass(line.kind)} ${
                                                can_write && line.number != null
                                                    ? 'cursor-pointer hover:brightness-125'
                                                    : ''
                                            }`}
                                        >
                                            {line.number != null && (
                                                <span className="mr-3 text-kiln-muted select-none">{line.number}</span>
                                            )}
                                            {line.kind === 'add' ? '+' : line.kind === 'del' ? '-' : ' '}
                                            {line.text || ' '}
                                        </div>
                                        {commentsUnder(file.path, line.number ?? -1).map((comment) => (
                                            <div
                                                key={comment.id}
                                                className="border-l-2 border-amber-600 bg-kiln-surface px-6 py-2"
                                            >
                                                <p className="font-mono text-xs text-kiln-muted">
                                                    {comment.user?.name ?? 'unknown'} on line {comment.line}
                                                </p>
                                                <p className="mt-1 whitespace-pre-wrap text-xs text-kiln-text">
                                                    {comment.body}
                                                </p>
                                            </div>
                                        ))}
                                        {anchor?.path === file.path && anchor.line === line.number && (
                                            <Form
                                                action={`/change-requests/${change_request.id}/diff-comments`}
                                                method="post"
                                                className="border-l-2 border-amber-600 bg-kiln-surface px-6 py-2"
                                            >
                                                {({ processing }) => (
                                                    <>
                                                        <input type="hidden" name="path" value={file.path} />
                                                        <input type="hidden" name="line" value={anchor.line} />
                                                        <textarea
                                                            name="body"
                                                            rows={2}
                                                            placeholder={`on ${file.path}:${anchor.line}`}
                                                            className="w-full rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                                        />
                                                        <div className="mt-1 flex gap-2">
                                                            <button
                                                                type="submit"
                                                                disabled={processing}
                                                                className="rounded bg-amber-500 px-3 py-1 font-mono text-xs font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-40"
                                                            >
                                                                comment
                                                            </button>
                                                            <button
                                                                type="button"
                                                                onClick={() => setAnchor(null)}
                                                                className="font-mono text-xs text-kiln-muted hover:text-kiln-text"
                                                            >
                                                                cancel
                                                            </button>
                                                        </div>
                                                    </>
                                                )}
                                            </Form>
                                        )}
                                    </div>
                                ))}
                            </pre>
                        </section>
                    ))}
                </div>
            )}
        </main>
    );
}
