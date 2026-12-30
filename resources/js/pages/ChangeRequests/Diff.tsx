import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { FormField } from '../../components/form_field';
import { ChangeRequestTabs } from '../../components/change_request_tabs';
import { KilnMark } from '../../components/kiln_mark';
import { ScrollX } from '../../components/scroll_x';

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
        ? 'bg-kiln-success/10 text-kiln-success'
        : kind === 'del'
          ? 'bg-kiln-danger/10 text-kiln-danger'
          : kind === 'hunk'
            ? 'text-kiln-muted'
            : 'text-kiln-dim';

/// The diff: what this change touches, file by file, against the base branch.
export default function Diff({ change_request, repository, files, comments, can_write }: Props) {
    // The line a new note anchors to: the file and the new-side number.
    const [anchor, setAnchor] = useState<{ path: string; line: number } | null>(null);

    const commentsUnder = (path: string, line: number) =>
        comments.filter((comment) => comment.path === path && comment.line === line);
    return (
        <div className="mx-auto min-h-screen max-w-4xl bg-kiln-bg px-6 py-10 text-kiln-text">
            <Link
                href={`/change-requests/${change_request.id}`}
                className="break-all font-mono text-xs text-kiln-muted hover:text-kiln-text"
            >
                ← #{change_request.number} {change_request.title}
            </Link>
            <div className="mt-2 flex flex-wrap items-baseline justify-between gap-2">
                <h1 className="flex items-center gap-2 font-mono text-xl text-ember-bright">
                    <KilnMark className="h-6 w-6 shrink-0 text-ember" />
                    the diff
                </h1>
                <p className="min-w-0 break-words font-mono text-xs text-kiln-muted">
                    {repository.name} · {change_request.base_branch} ← {change_request.head_branch} · {files.length}{' '}
                    {files.length === 1 ? 'file' : 'files'}
                </p>
                <Link
                    href={`/change-requests/${change_request.id}#review`}
                    className="shrink-0 font-mono text-xs text-ember-bright hover:underline"
                >
                    review →
                </Link>
            </div>

            <ChangeRequestTabs changeRequestId={change_request.id} active="diff" />

            {files.length === 0 ? (
                <p className="mt-6 rounded-lg border border-kiln-border bg-kiln-surface p-6 font-mono text-xs text-kiln-muted">
                    nothing changed yet — edit a file in the worktree.
                </p>
            ) : (
                <div className="mt-6 space-y-4">
                    {files.map((file) => (
                        <section
                            key={file.path}
                            className="min-w-0 overflow-hidden rounded-lg border border-kiln-border"
                        >
                            <h2 className="break-all border-b border-kiln-border bg-kiln-surface px-4 py-2 font-mono text-xs text-ember-bright">
                                {file.path}
                            </h2>
                            <ScrollX>
                                <pre className="bg-kiln-bg p-0 font-mono text-xs leading-5">
                                    {file.lines.map((line, index) => (
                                        <div key={index}>
                                            <div
                                                role={can_write && line.number != null ? 'button' : undefined}
                                                tabIndex={can_write && line.number != null ? 0 : undefined}
                                                aria-label={
                                                    can_write && line.number != null
                                                        ? `comment on line ${line.number} of ${file.path}`
                                                        : undefined
                                                }
                                                onClick={() =>
                                                    can_write &&
                                                    line.number != null &&
                                                    setAnchor({ path: file.path, line: line.number })
                                                }
                                                onKeyDown={(event) => {
                                                    if (
                                                        (event.key === 'Enter' || event.key === ' ') &&
                                                        can_write &&
                                                        line.number != null
                                                    ) {
                                                        event.preventDefault();
                                                        setAnchor({ path: file.path, line: line.number });
                                                    }
                                                }}
                                                className={`px-4 whitespace-pre ${lineClass(line.kind)} ${
                                                    can_write && line.number != null
                                                        ? 'cursor-pointer hover:brightness-125'
                                                        : ''
                                                }`}
                                            >
                                                {line.number != null && (
                                                    <span className="mr-3 text-kiln-muted select-none">
                                                        {line.number}
                                                    </span>
                                                )}
                                                {line.kind === 'add' ? '+' : line.kind === 'del' ? '-' : ' '}
                                                {line.text || ' '}
                                            </div>
                                            {commentsUnder(file.path, line.number ?? -1).map((comment) => (
                                                <div
                                                    key={comment.id}
                                                    className="border-l-2 border-ember-deep bg-kiln-surface px-6 py-2"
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
                                                    className="border-l-2 border-ember-deep bg-kiln-surface px-6 py-2"
                                                >
                                                    {({ processing }) => (
                                                        <>
                                                            <input type="hidden" name="path" value={file.path} />
                                                            <input type="hidden" name="line" value={anchor.line} />
                                                            <FormField
                                                                as="textarea"
                                                                name="body"
                                                                label={`comment on ${file.path}:${anchor.line}`}
                                                                rows={2}
                                                                placeholder={`on ${file.path}:${anchor.line}`}
                                                                className="[&_textarea]:rounded [&_textarea]:border-kiln-border [&_textarea]:bg-kiln-surface2 [&_textarea]:px-2 [&_textarea]:py-1 [&_textarea]:font-mono [&_textarea]:text-xs"
                                                            />
                                                            <div className="mt-1 flex gap-2">
                                                                <button
                                                                    type="submit"
                                                                    disabled={processing}
                                                                    className="rounded bg-ember px-3 py-1 font-mono text-xs font-medium text-kiln-bg hover:bg-ember-bright disabled:opacity-40"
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
                            </ScrollX>
                        </section>
                    ))}
                </div>
            )}
        </div>
    );
}
