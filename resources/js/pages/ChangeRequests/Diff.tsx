import { Link } from '@inertiajs/react';

import { KilnMark } from '../../components/kiln_mark';

type DiffLine = { kind: string; text: string };
type DiffFile = { path: string; lines: DiffLine[] };

type Props = {
    change_request: { id: number; number: number; title: string; head_branch: string; base_branch: string };
    repository: { name: string };
    files: DiffFile[];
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
export default function Diff({ change_request, repository, files }: Props) {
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
                    {repository.name} · {change_request.base_branch} ← {change_request.head_branch} ·{' '}
                    {files.length} {files.length === 1 ? 'file' : 'files'}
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
                                    <div key={index} className={`px-4 whitespace-pre ${lineClass(line.kind)}`}>
                                        {line.kind === 'add' ? '+' : line.kind === 'del' ? '-' : ' '}
                                        {line.text || ' '}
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
