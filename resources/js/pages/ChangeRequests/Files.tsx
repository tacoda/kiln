import { Form, Link, router } from '@inertiajs/react';
import ReactCodeMirror from '@uiw/react-codemirror';
import { EditorView } from '@codemirror/view';
import { useEffect, useMemo, useRef, useState } from 'react';
import { useEcho } from '@laravel/echo-react';

import { Button } from '../../components/button';
import { ChangeRequestTabs } from '../../components/change_request_tabs';
import { ConfirmDialog } from '../../components/confirm_dialog';
import { ConfirmForm } from '../../components/confirm_form';
import { FormField } from '../../components/form_field';
import { KilnMark } from '../../components/kiln_mark';
import { ScrollX } from '../../components/scroll_x';

type WorktreeFile = { path: string; size: number; is_text: boolean };

type Props = {
    change_request: { id: number; number: number; title: string; head_branch: string; state: string };
    repository: { name: string };
    files: WorktreeFile[];
    changed: string[];
    selected: string | null;
    rebasing: boolean;
    conflicts: string[];
    console: number | null;
    console_runs: ConsoleRun[];
    can_write: boolean;
    worktree_missing: boolean;
};

type ConsoleRun = {
    id: number;
    command: string;
    output: string | null;
    status: string;
};

// The dark ember theme for the editor: clay surfaces, warm caret.
const kilnTheme = EditorView.theme({
    '&': { backgroundColor: '#191411', color: '#ece4da', height: '100%' },
    '.cm-content': { caretColor: '#f97316' },
    '.cm-gutters': { backgroundColor: '#191411', color: '#8a7a6b', border: 'none' },
    '.cm-activeLine': { backgroundColor: '#201914' },
    '.cm-activeLineGutter': { backgroundColor: '#201914' },
    '&.cm-focused': { outline: 'none' },
});

export default function Files({
    change_request,
    repository,
    files,
    changed,
    selected,
    rebasing,
    conflicts,
    console_runs,
    can_write,
    worktree_missing,
}: Props) {
    const [path, setPath] = useState<string | null>(selected);
    const [content, setContent] = useState('');
    const [dirty, setDirty] = useState(false);
    const [binary, setBinary] = useState(false);
    const [loading, setLoading] = useState(false);
    const [loadError, setLoadError] = useState<string | null>(null);
    const [retry, setRetry] = useState(0);
    // Unsaved-guard dialogs: switching files in-app, and leaving via a tab or
    // link, both ask before discarding the dirty buffer (beforeunload covers
    // full page unloads).
    const [confirmSwitch, setConfirmSwitch] = useState<string | null>(null);
    const [confirmLeave, setConfirmLeave] = useState<string | null>(null);
    const allowNavigation = useRef(false);
    const [consoleRefreshFailed, setConsoleRefreshFailed] = useState(false);

    const selectedFile = files.find((file) => file.path === path);

    const groups = useMemo(() => {
        const grouped = new Map<string, WorktreeFile[]>();

        for (const file of files) {
            const slash = file.path.lastIndexOf('/');
            const directory = slash < 0 ? '' : file.path.slice(0, slash);

            grouped.set(directory, [...(grouped.get(directory) ?? []), file]);
        }

        return [...grouped.entries()].sort(([left], [right]) => left.localeCompare(right));
    }, [files]);

    // Load the selected file's contents from the content endpoint.
    useEffect(() => {
        if (!path) {
            setContent('');
            setBinary(false);
            return;
        }

        if (selectedFile && (!selectedFile.is_text || selectedFile.size >= 1_000_000)) {
            setBinary(true);
            setContent('');
            return;
        }

        setBinary(false);
        setLoadError(null);
        setLoading(true);

        fetch(`/change-requests/${change_request.id}/files/content?path=${encodeURIComponent(path)}`)
            .then((response) => {
                if (!response.ok) {
                    throw new Error(`could not load ${path} (${response.status})`);
                }

                return response.json();
            })
            .then((data: { content: string }) => setContent(data.content))
            .catch((error: Error) => {
                setContent('');
                setLoadError(error.message);
            })
            .finally(() => setLoading(false));
    }, [path, files, retry]);

    // The console's live output: the run the page was opened for streams in
    // over the channel; when it finishes, the stored rows replace the tail.
    const [live, setLive] = useState<Record<number, string>>({});

    useEcho(`console.${change_request.id}`, '.console.appended', (event: { run: number; text: string }) => {
        setLive((current) => ({ ...current, [event.run]: (current[event.run] ?? '') + event.text }));
    });

    useEcho(`console.${change_request.id}`, '.console.finished', () => {
        // A failed background refresh keeps the page and says so, instead of
        // blanking silently.
        router.reload({
            only: ['console_runs'],
            onError: () => setConsoleRefreshFailed(true),
            onSuccess: () => setConsoleRefreshFailed(false),
        });
    });

    useEffect(() => {
        if (!dirty) {
            return;
        }

        const warn = (event: BeforeUnloadEvent) => {
            event.preventDefault();
        };

        window.addEventListener('beforeunload', warn);

        return () => window.removeEventListener('beforeunload', warn);
    }, [dirty]);

    // In-app navigation (tabs, links) while the buffer is dirty asks first.
    useEffect(() => {
        if (!dirty) {
            return;
        }

        return router.on('before', (event) => {
            // The guard covers navigation only: form posts (save, commit, rebase
            // continue) are not leaving the page, so they must not be blocked.
            if (allowNavigation.current || event.detail.visit.method !== 'get') {
                return;
            }

            event.preventDefault();
            setConfirmLeave(event.detail.visit.url.href);
        });
    }, [dirty]);

    const isChanged = (file: WorktreeFile) => changed.some((line) => line.endsWith(file.path));
    const isConflicted = (file: WorktreeFile) => conflicts.includes(file.path);

    return (
        <div className="mx-auto min-h-screen max-w-6xl bg-kiln-bg px-6 py-10 text-kiln-text">
            <Link
                href={`/change-requests/${change_request.id}`}
                className="break-all font-mono text-xs text-kiln-muted hover:text-kiln-text"
            >
                ← #{change_request.number} {change_request.title}
            </Link>
            <div className="mt-2 flex flex-wrap items-center justify-between gap-2">
                <h1 className="flex items-center gap-2 font-mono text-xl text-ember-bright">
                    <KilnMark className="h-6 w-6 shrink-0 text-ember" />
                    the worktree
                </h1>
                <p className="min-w-0 break-words font-mono text-xs text-kiln-muted">
                    {repository.name} · {change_request.head_branch}
                </p>
            </div>

            <ChangeRequestTabs changeRequestId={change_request.id} active="files" />

            {worktree_missing && (
                <section className="mt-4 rounded-lg border border-ember/40 bg-kiln-surface p-4">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-ember-bright">
                        the worktree is gone
                    </h2>
                    <p className="mt-1 text-sm text-kiln-dim">
                        The branch and the record are still here. Recreate the worktree to keep editing, or close the
                        change request.
                    </p>
                    <Form action={`/change-requests/${change_request.id}/worktrees`} method="post" className="mt-3">
                        {({ processing }) => (
                            <Button
                                type="submit"
                                processing={processing}
                                className="px-4 py-1.5 font-mono text-xs font-medium"
                            >
                                recreate worktree
                            </Button>
                        )}
                    </Form>
                </section>
            )}

            {rebasing && (
                <section className="mt-4 rounded-lg border border-ember/40 bg-kiln-surface p-4">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-ember-bright">rebase in progress</h2>
                    <p className="mt-1 text-sm text-kiln-dim">
                        The branch is rebasing onto the base branch and waiting on {conflicts.length} conflicted{' '}
                        {conflicts.length === 1 ? 'file' : 'files'}:{' '}
                        <span className="break-all font-mono text-xs text-ember-bright">
                            {conflicts.join(', ') || 'none'}
                        </span>
                        . Open each one, keep the parts you want, save, then continue the rebase.
                    </p>
                    <div className="mt-3 flex flex-wrap gap-2">
                        <Form action={`/change-requests/${change_request.id}/rebases/continue`} method="post">
                            {({ processing }) => (
                                <Button
                                    type="submit"
                                    processing={processing}
                                    className="px-4 py-1.5 font-mono text-xs font-medium"
                                >
                                    Continue rebase
                                </Button>
                            )}
                        </Form>
                        <Form action={`/change-requests/${change_request.id}/rebases/abort`} method="post">
                            {({ processing }) => (
                                <Button
                                    type="submit"
                                    processing={processing}
                                    variant="secondary"
                                    className="px-3 py-1.5 font-mono text-xs"
                                >
                                    Abort rebase
                                </Button>
                            )}
                        </Form>
                    </div>
                </section>
            )}

            <div className="mt-6 grid grid-cols-1 gap-4 md:grid-cols-[240px_1fr]">
                {/* The file tree */}
                <aside className="min-w-0 rounded-lg border border-kiln-border bg-kiln-surface p-3">
                    <h2 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">files</h2>
                    <ul className="max-h-[420px] space-y-1 overflow-auto">
                        {groups.map(([directory, directoryFiles]) => (
                            <li key={directory || '.'}>
                                <p className="px-2 pt-1 font-mono text-[10px] uppercase tracking-wider text-kiln-muted">
                                    {directory || '.'}
                                </p>
                                <ul className="space-y-0.5">
                                    {directoryFiles.map((file) => {
                                        const name = file.path.split('/').pop() ?? file.path;

                                        return (
                                            <li key={file.path}>
                                                <button
                                                    type="button"
                                                    title={file.path}
                                                    onClick={() => {
                                                        if (dirty && file.path !== path) {
                                                            setConfirmSwitch(file.path);
                                                            return;
                                                        }

                                                        setPath(file.path);
                                                        setDirty(false);
                                                    }}
                                                    className={`w-full truncate rounded px-2 py-1 text-left font-mono text-xs ${
                                                        path === file.path
                                                            ? 'bg-kiln-surface2 text-ember-bright'
                                                            : 'text-kiln-dim hover:text-kiln-text'
                                                    }`}
                                                >
                                                    {isConflicted(file) ? (
                                                        <span className="mr-1 text-kiln-danger">●</span>
                                                    ) : (
                                                        isChanged(file) && <span className="mr-1 text-ember">●</span>
                                                    )}
                                                    {name}
                                                </button>
                                            </li>
                                        );
                                    })}
                                </ul>
                            </li>
                        ))}
                    </ul>

                    {path && can_write && change_request.state === 'open' && !worktree_missing && (
                        <div className="mt-3 space-y-2 border-t border-kiln-border pt-3">
                            <Form
                                key={`rename-${path}`}
                                action={`/change-requests/${change_request.id}/files/rename`}
                                method="post"
                                className="space-y-1"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <input type="hidden" name="path" value={path} />
                                        <FormField
                                            name="new_path"
                                            label="New path"
                                            defaultValue={path}
                                            className="[&_input]:rounded [&_input]:border-kiln-border [&_input]:bg-kiln-surface2 [&_input]:px-2 [&_input]:py-1 [&_input]:font-mono [&_input]:text-xs"
                                        />
                                        {errors.new_path && (
                                            <p className="text-xs text-kiln-danger">{errors.new_path}</p>
                                        )}
                                        <Button
                                            type="submit"
                                            processing={processing}
                                            variant="secondary"
                                            className="px-2 py-1 font-mono text-xs"
                                        >
                                            rename
                                        </Button>
                                    </>
                                )}
                            </Form>

                            <ConfirmForm
                                action={`/change-requests/${change_request.id}/files/delete`}
                                title={`Delete ${path}?`}
                                body="Removes the file from the worktree on the next commit; the file stays in git history. This cannot be undone."
                                confirmLabel="delete file"
                                label="delete file"
                                variant="ghost"
                                buttonClassName="font-mono text-xs"
                            >
                                <input type="hidden" name="path" value={path} />
                            </ConfirmForm>
                        </div>
                    )}

                    <Form
                        action={`/change-requests/${change_request.id}/files/new`}
                        method="post"
                        className="mt-3 flex gap-1"
                    >
                        {({ processing }) => (
                            <>
                                <FormField
                                    name="path"
                                    label="New file path"
                                    placeholder="new/file.txt"
                                    className="min-w-0 flex-1 [&_input]:rounded [&_input]:border-kiln-border [&_input]:bg-kiln-surface2 [&_input]:px-2 [&_input]:py-1 [&_input]:font-mono [&_input]:text-xs"
                                />
                                <Button
                                    type="submit"
                                    processing={processing}
                                    variant="secondary"
                                    aria-label="new file"
                                    className="px-2 py-1 text-xs"
                                >
                                    +
                                </Button>
                            </>
                        )}
                    </Form>
                </aside>

                {/* The editor */}
                <section className="min-w-0 rounded-lg border border-kiln-border bg-kiln-surface">
                    <header className="flex flex-wrap items-center justify-between gap-2 border-b border-kiln-border px-4 py-2">
                        <span className="min-w-0 truncate font-mono text-xs text-kiln-dim">
                            {path ?? 'no file selected'}
                        </span>
                        {dirty && <span className="shrink-0 font-mono text-xs text-ember">unsaved</span>}
                    </header>

                    {path && !binary ? (
                        loading ? (
                            <div className="p-6 font-mono text-xs text-kiln-muted">loading…</div>
                        ) : loadError ? (
                            <div className="p-6">
                                <p role="alert" className="font-mono text-xs text-kiln-danger">
                                    {loadError}
                                </p>
                                <Button
                                    variant="secondary"
                                    className="mt-3 px-3 py-1 font-mono text-xs"
                                    onClick={() => setRetry((current) => current + 1)}
                                >
                                    retry
                                </Button>
                            </div>
                        ) : (
                            <ScrollX>
                                <ReactCodeMirror
                                    value={content}
                                    height="420px"
                                    theme={kilnTheme}
                                    extensions={[EditorView.lineWrapping]}
                                    basicSetup={{ foldGutter: false }}
                                    onChange={(value) => {
                                        setContent(value);
                                        setDirty(true);
                                    }}
                                />
                            </ScrollX>
                        )
                    ) : binary ? (
                        <div className="p-6 font-mono text-xs text-kiln-muted">
                            binary file — {selectedFile?.size ?? 0} bytes
                        </div>
                    ) : (
                        <div className="p-6 font-mono text-xs text-kiln-muted">pick a file from the tree</div>
                    )}

                    {/* Save: writes to the worktree; commit is separate and explicit. A
                        successful save clears the unsaved indicator. */}
                    <Form
                        action={`/change-requests/${change_request.id}/files/save`}
                        method="post"
                        className="border-t border-kiln-border px-4 py-3"
                        onSuccess={() => setDirty(false)}
                    >
                        {({ processing }) => (
                            <>
                                <input type="hidden" name="path" value={path ?? ''} />
                                <input type="hidden" name="content" value={content} />
                                <Button
                                    type="submit"
                                    processing={processing}
                                    disabled={!path || binary || !dirty}
                                    className="px-3 py-1.5 font-mono text-xs font-medium"
                                >
                                    Save to worktree
                                </Button>
                            </>
                        )}
                    </Form>
                </section>
            </div>

            {/* Commit and fire: the explicit decision, gated like land. */}
            <section className="mt-4 rounded-lg border border-kiln-border bg-kiln-surface p-4">
                <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">commit &amp; fire</h2>
                <p className="mt-1 text-sm text-kiln-dim">
                    {rebasing
                        ? 'A rebase is in progress — settle its conflicts and continue it before committing.'
                        : `Commits everything in the worktree to ${change_request.head_branch} and fires checks on the new tip. Changed files: ${changed.length}.`}
                </p>
                <Form
                    action={`/change-requests/${change_request.id}/files/commit`}
                    method="post"
                    className="mt-3 flex flex-wrap gap-2"
                >
                    {({ processing }) => (
                        <>
                            <FormField
                                name="message"
                                label="Commit message"
                                placeholder="Commit message"
                                className="min-w-0 flex-1 [&_input]:rounded [&_input]:border-kiln-border [&_input]:bg-kiln-surface2 [&_input]:px-3 [&_input]:py-1.5 [&_input]:font-mono [&_input]:text-sm"
                            />
                            <Button
                                type="submit"
                                processing={processing}
                                disabled={changed.length === 0 || rebasing || worktree_missing}
                                className="px-4 py-1.5 text-xs"
                            >
                                Commit &amp; fire checks
                            </Button>
                        </>
                    )}
                </Form>
            </section>

            {/* The console: one command in the worktree, output streaming,
                the log kept with the request's other evidence. */}
            <section className="mt-4 rounded-lg border border-kiln-border bg-kiln-surface p-4">
                <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">the console</h2>
                {can_write && change_request.state === 'open' && !worktree_missing && (
                    <Form
                        action={`/change-requests/${change_request.id}/files/console`}
                        method="post"
                        className="mt-3 flex flex-wrap gap-2"
                    >
                        {({ processing }) => (
                            <>
                                <FormField
                                    name="command"
                                    label="Console command"
                                    placeholder="cargo test"
                                    className="min-w-0 flex-1 [&_input]:rounded [&_input]:border-kiln-border [&_input]:bg-kiln-surface2 [&_input]:px-3 [&_input]:py-1.5 [&_input]:font-mono [&_input]:text-sm"
                                />
                                <Button type="submit" processing={processing} className="px-4 py-1.5 text-xs">
                                    Run
                                </Button>
                            </>
                        )}
                    </Form>
                )}
                {consoleRefreshFailed && (
                    <p role="alert" className="mt-2 font-mono text-[10px] text-kiln-danger">
                        could not refresh the console — showing the last stored output
                    </p>
                )}
                {console_runs.length > 0 && (
                    <ul className="mt-3 space-y-2">
                        {console_runs.map((run) => {
                            const output = live[run.id] ?? run.output ?? '';

                            return (
                                <li key={run.id} className="rounded border border-kiln-border bg-kiln-surface2 p-2">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <span className="min-w-0 break-all font-mono text-xs text-kiln-text">
                                            $ {run.command}
                                        </span>
                                        <span
                                            className={`font-mono text-xs ${
                                                run.status === 'running'
                                                    ? 'text-ember-bright'
                                                    : run.status === 'succeeded'
                                                      ? 'text-kiln-success'
                                                      : 'text-kiln-danger'
                                            }`}
                                        >
                                            {run.status}
                                        </span>
                                    </div>
                                    {output && (
                                        <pre className="mt-1 max-h-48 overflow-auto whitespace-pre-wrap font-mono text-xs text-kiln-dim">
                                            {output}
                                        </pre>
                                    )}
                                </li>
                            );
                        })}
                    </ul>
                )}
            </section>

            <ConfirmDialog
                open={confirmSwitch !== null}
                title={`Switch to ${confirmSwitch ?? ''}?`}
                body={`Your changes in ${path ?? 'the open file'} are unsaved and will be lost.`}
                confirmLabel="discard changes"
                cancelLabel="keep editing"
                danger
                onConfirm={() => {
                    const target = confirmSwitch;
                    setConfirmSwitch(null);

                    if (target) {
                        setPath(target);
                        setDirty(false);
                    }
                }}
                onCancel={() => setConfirmSwitch(null)}
            />
            <ConfirmDialog
                open={confirmLeave !== null}
                title="Leave the worktree?"
                body={`Your changes in ${path ?? 'the open file'} are unsaved and will be lost.`}
                confirmLabel="leave anyway"
                cancelLabel="keep editing"
                danger
                onConfirm={() => {
                    const url = confirmLeave;
                    setConfirmLeave(null);
                    allowNavigation.current = true;

                    if (url) {
                        router.visit(url, {
                            onFinish: () => {
                                allowNavigation.current = false;
                            },
                        });
                    }
                }}
                onCancel={() => setConfirmLeave(null)}
            />
        </div>
    );
}
