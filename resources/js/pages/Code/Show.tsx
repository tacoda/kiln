import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { EmptyState } from '../../components/empty_state';
import { renderMarkdown } from '../../lib/markdown';
import { ScrollX } from '../../components/scroll_x';

type TreeEntry = { name: string; path: string; is_dir: boolean; size: number | null };
type Breadcrumb = { name: string; path: string };
type BranchOption = { name: string; is_default: boolean };

type FileView = {
    path: string;
    size: number;
    binary: boolean;
    too_large: boolean;
    is_image: boolean;
    is_markdown: boolean;
    lines: string[] | null;
    raw_url: string;
};

type CommitInfo = { sha: string; subject: string; author: string; email: string; date: string };

type BlameLine = CommitInfo & { line: number };

type Blame = {
    path: string;
    supported: boolean;
    reason: string | null;
    truncated: boolean;
    lines: BlameLine[];
    commits: CommitInfo[];
};

type Props = {
    repository: { id: number; name: string };
    branch: string;
    default_branch: string;
    path: string;
    breadcrumbs: Breadcrumb[];
    branches: BranchOption[];
    entries: TreeEntry[];
    file: FileView | null;
    blame: Blame | null;
};

const formatSize = (size: number | null) => {
    if (size == null) return '';
    if (size < 1024) return `${size} B`;
    if (size < 1024 * 1024) return `${(size / 1024).toFixed(1)} KB`;
    return `${(size / (1024 * 1024)).toFixed(1)} MB`;
};

export default function Show({
    repository,
    branch,
    default_branch,
    path,
    breadcrumbs,
    branches,
    entries,
    file,
    blame,
}: Props) {
    const [preview, setPreview] = useState(false);

    const codeUrl = (entryPath: string, ref: string) =>
        entryPath === ''
            ? `/repositories/${repository.id}/code?ref=${encodeURIComponent(ref)}`
            : `/repositories/${repository.id}/code/${encodeURIComponent(entryPath)}?ref=${encodeURIComponent(ref)}`;

    const pageUrl = usePage().url;
    const params = new URLSearchParams(pageUrl.split('?')[1] ?? '');
    const currentRef = params.get('ref') ?? branch;
    const traceOn = params.get('trace') === '1';

    // The same page with the trace toggle flipped, keeping the selected ref.
    const traceUrl = (on: boolean) => {
        const next = new URLSearchParams(params);
        if (on) next.set('trace', '1');
        else next.delete('trace');
        const base =
            path === ''
                ? `/repositories/${repository.id}/code`
                : `/repositories/${repository.id}/code/${encodeURIComponent(path)}`;
        return `${base}?${next.toString()}`;
    };

    const commitUrl = (sha: string) => `/repositories/${repository.id}/commit/${sha}`;

    return (
        <div className="mx-auto max-w-3xl">
            <Link
                href={`/repositories/${repository.id}?tab=code`}
                className="break-all font-mono text-xs text-kiln-muted hover:text-kiln-text"
            >
                ← {repository.name}
            </Link>

            <div className="mt-2 flex flex-wrap items-center gap-2">
                <h1 className="break-all font-mono text-2xl text-ember-bright">{repository.name}</h1>
                <select
                    aria-label="branch"
                    className="rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs text-kiln-text"
                    value={currentRef}
                    onChange={(event) => {
                        router.visit(codeUrl(path, event.target.value));
                    }}
                >
                    {branches.map((option) => (
                        <option key={option.name} value={option.name}>
                            {option.name}
                            {option.is_default ? ' (default)' : ''}
                        </option>
                    ))}
                </select>
                {branch === default_branch && (
                    <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-ember-bright">
                        default
                    </span>
                )}
            </div>

            <nav aria-label="breadcrumbs" className="mt-3 break-all font-mono text-xs text-kiln-muted">
                {breadcrumbs.map((crumb, index) => (
                    <span key={index}>
                        {index > 0 && ' / '}
                        {index === breadcrumbs.length - 1 && !file ? (
                            <span className="text-kiln-text">{crumb.name}</span>
                        ) : (
                            <Link
                                href={codeUrl(crumb.path, branch)}
                                className="hover:text-ember-bright hover:underline"
                            >
                                {crumb.name}
                            </Link>
                        )}
                    </span>
                ))}
            </nav>

            {file === null ? (
                <section className="mt-4">
                    {entries.length === 0 ? (
                        <EmptyState hint="This directory is empty at this ref." />
                    ) : (
                        <ul className="divide-y divide-kiln-border rounded-lg border border-kiln-border">
                            {entries.map((entry) => (
                                <li key={entry.path}>
                                    <Link
                                        href={codeUrl(entry.path, branch)}
                                        className="flex items-center gap-3 px-3 py-2 hover:bg-kiln-surface2"
                                    >
                                        <span
                                            className={`min-w-0 break-all font-mono text-sm ${entry.is_dir ? 'text-ember-bright' : 'text-kiln-text'}`}
                                        >
                                            {entry.name}
                                            {entry.is_dir && <span className="text-kiln-muted">/</span>}
                                        </span>
                                        {!entry.is_dir && (
                                            <span className="ml-auto shrink-0 font-mono text-xs text-kiln-muted">
                                                {formatSize(entry.size)}
                                            </span>
                                        )}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            ) : (
                <section className="mt-4">
                    {entries.length > 0 && (
                        <ul className="mb-3 flex flex-wrap gap-1 font-mono text-xs">
                            {entries.map((entry) => (
                                <li key={entry.path}>
                                    <Link
                                        href={codeUrl(entry.path, branch)}
                                        className={`break-all rounded border px-1.5 py-0.5 hover:border-ember ${
                                            entry.path === file.path
                                                ? 'border-ember text-ember-bright'
                                                : 'border-kiln-border text-kiln-dim'
                                        }`}
                                    >
                                        {entry.name}
                                        {entry.is_dir && '/'}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    )}
                    <div className="mb-2 flex flex-wrap items-center gap-2">
                        <span className="font-mono text-xs text-kiln-muted">{formatSize(file.size)}</span>
                        <a
                            href={file.raw_url}
                            className="rounded border border-kiln-border px-2 py-0.5 font-mono text-xs text-kiln-dim hover:border-ember hover:text-ember-bright"
                        >
                            download
                        </a>
                        <button
                            type="button"
                            aria-pressed={traceOn}
                            onClick={() => router.visit(traceUrl(!traceOn))}
                            className="rounded border border-kiln-border px-2 py-0.5 font-mono text-xs text-kiln-dim hover:border-ember hover:text-ember-bright focus-visible:outline-2 focus-visible:outline-ember"
                        >
                            {traceOn ? 'lines' : 'trace lines'}
                        </button>
                        {file.is_markdown && !file.binary && !file.too_large && (
                            <button
                                type="button"
                                onClick={() => setPreview((value) => !value)}
                                className="rounded border border-kiln-border px-2 py-0.5 font-mono text-xs text-kiln-dim hover:border-ember hover:text-ember-bright"
                            >
                                {preview ? 'code' : 'preview'}
                            </button>
                        )}
                    </div>

                    {traceOn && blame ? (
                        blame.supported && file.lines ? (
                            <ScrollX>
                                <pre className="rounded-lg border border-kiln-border bg-kiln-bg font-mono text-xs leading-5">
                                    {blame.lines.map((entry, index) => {
                                        // Show the commit head once per run of lines it owns.
                                        const showHead = index === 0 || blame.lines[index - 1].sha !== entry.sha;
                                        return (
                                            <div
                                                key={entry.line}
                                                className="flex whitespace-pre px-4 text-kiln-dim hover:bg-kiln-surface2"
                                            >
                                                <span className="w-12 shrink-0 select-none pr-3 text-right text-kiln-muted">
                                                    {entry.line}
                                                </span>
                                                <span className="w-44 shrink-0 truncate pr-3 text-kiln-muted">
                                                    {showHead && (
                                                        <Link
                                                            href={commitUrl(entry.sha)}
                                                            className="text-ember-bright hover:underline focus-visible:outline-2 focus-visible:outline-ember"
                                                            title={`${entry.subject} — ${entry.author} <${entry.email}> · ${new Date(entry.date).toLocaleString()}`}
                                                            aria-label={`line ${entry.line}: ${entry.subject} by ${entry.author}, commit ${entry.sha.slice(0, 7)}`}
                                                        >
                                                            {entry.sha.slice(0, 7)} {entry.author}
                                                        </Link>
                                                    )}
                                                </span>
                                                <span>{file.lines?.[entry.line - 1] ?? ''}</span>
                                            </div>
                                        );
                                    })}
                                </pre>
                                {blame.truncated && (
                                    <p className="mt-1 font-mono text-xs text-kiln-muted">
                                        blame capped at {blame.lines.length} lines — the commit list below carries the
                                        rest.
                                    </p>
                                )}
                            </ScrollX>
                        ) : (
                            <section className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                                <p className="break-all font-mono text-xs text-kiln-muted">
                                    {blame.reason ?? 'line-by-line trace is not available for this file'} — commits that
                                    touched {blame.path}:
                                </p>
                                {blame.commits.length === 0 ? (
                                    <p className="mt-2 font-mono text-xs text-kiln-muted">no commits touched it.</p>
                                ) : (
                                    <ul className="mt-2 space-y-1">
                                        {blame.commits.map((commit) => (
                                            <li
                                                key={commit.sha}
                                                className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm"
                                            >
                                                <Link
                                                    href={commitUrl(commit.sha)}
                                                    className="font-mono text-xs text-ember-bright hover:underline focus-visible:outline-2 focus-visible:outline-ember"
                                                >
                                                    {commit.sha.slice(0, 7)}
                                                </Link>
                                                <span className="text-kiln-text">{commit.subject}</span>
                                                <span className="font-mono text-xs text-kiln-muted">
                                                    {commit.author}
                                                </span>
                                                <span
                                                    className="font-mono text-xs text-kiln-muted"
                                                    title={new Date(commit.date).toLocaleString()}
                                                >
                                                    {new Date(commit.date).toLocaleString()}
                                                </span>
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </section>
                        )
                    ) : file.too_large ? (
                        <p className="break-all rounded-lg border border-kiln-border bg-kiln-surface p-4 font-mono text-xs text-kiln-muted">
                            {file.path} is {formatSize(file.size)} — too large to show inline. Use download to read it.
                        </p>
                    ) : file.binary ? (
                        <p className="break-all rounded-lg border border-kiln-border bg-kiln-surface p-4 font-mono text-xs text-kiln-muted">
                            {file.path} is a binary file. Use download to read it.
                        </p>
                    ) : file.is_image ? (
                        <img
                            src={file.raw_url}
                            alt={file.path}
                            className="max-h-[32rem] rounded-lg border border-kiln-border bg-kiln-surface object-contain"
                        />
                    ) : preview && file.is_markdown && file.lines ? (
                        <ScrollX>
                            <div
                                className="prose-invert max-w-none rounded-lg border border-kiln-border bg-kiln-surface p-4 text-sm text-kiln-text [&_a]:text-ember-bright [&_code]:rounded [&_code]:bg-kiln-bg [&_code]:px-1 [&_h1]:mb-2 [&_h1]:font-mono [&_h1]:text-xl [&_h2]:mb-2 [&_h2]:mt-4 [&_h2]:font-mono [&_h2]:text-lg [&_h3]:mb-1 [&_h3]:mt-3 [&_h3]:font-mono [&_p]:mb-2 [&_pre]:overflow-x-auto [&_pre]:rounded [&_pre]:bg-kiln-bg [&_pre]:p-3 [&_ul]:mb-2 [&_ul]:list-disc [&_ul]:pl-5"
                                dangerouslySetInnerHTML={{ __html: renderMarkdown(file.lines.join('\n')) }}
                            />
                        </ScrollX>
                    ) : file.lines ? (
                        <ScrollX>
                            <pre className="rounded-lg border border-kiln-border bg-kiln-bg font-mono text-xs leading-5">
                                {file.lines.map((line, index) => (
                                    <div key={index} className="flex whitespace-pre px-4 text-kiln-dim">
                                        <span className="w-12 shrink-0 select-none pr-3 text-right text-kiln-muted">
                                            {index + 1}
                                        </span>
                                        <span>{line}</span>
                                    </div>
                                ))}
                            </pre>
                        </ScrollX>
                    ) : null}
                </section>
            )}
        </div>
    );
}
