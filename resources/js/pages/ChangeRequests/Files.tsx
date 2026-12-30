import { Form, Link, router, usePage } from '@inertiajs/react';
import ReactCodeMirror from '@uiw/react-codemirror';
import { EditorView } from '@codemirror/view';
import { useEffect, useMemo, useRef, useState } from 'react';
import { useEcho } from '@laravel/echo-react';

import { Alert } from '../../components/alert';
import { Button } from '../../components/button';
import { ChangeRequestTabs } from '../../components/change_request_tabs';
import { ConfirmDialog } from '../../components/confirm_dialog';
import { FormField } from '../../components/form_field';
import { KilnMark } from '../../components/kiln_mark';
import { ScrollX } from '../../components/scroll_x';
import type { SharedProps } from '../../types';

type WorktreeFile = { path: string; size: number; is_text: boolean };

type Viewer = { id: number; name: string; last_seen_at: string };

type LastWriter = { writer: string; at: string; version: string | null };

type Conflict = { path: string; message: string; current_version: string | null };

// The rebase-conflict resolution surface: one conflicted file's sides and
// parsed hunks, served by the conflict endpoint.
type ConflictHunk = { ours: string; theirs: string; base?: string | null };

type ConflictDetail = {
    path: string;
    binary: boolean;
    base: string | null;
    ours: string | null;
    theirs: string | null;
    hunks: ConflictHunk[];
    remaining: string[];
};

type Props = {
    change_request: {
        id: number;
        number: number;
        title: string;
        head_branch: string;
        base_branch: string;
        state: string;
    };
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
    presence: Viewer[];
    last_writers: Record<string, LastWriter>;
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

// Reads the CSRF token from the XSRF-TOKEN cookie for plain fetch posts.
function csrfToken(): string {
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]*)/);
    return match ? decodeURIComponent(match[1]) : '';
}

async function postJson(url: string, payload: Record<string, unknown>) {
    const response = await fetch(url, {
        method: 'POST',
        headers: {
            'Content-Type': 'application/json',
            Accept: 'application/json',
            'X-XSRF-TOKEN': csrfToken(),
        },
        body: JSON.stringify(payload),
    });

    let body: Record<string, any> | null = null;

    try {
        body = await response.json();
    } catch {
        body = null;
    }

    return { status: response.status, ok: response.ok, body };
}

function formatTime(at: string): string {
    const date = new Date(at);
    return Number.isNaN(date.getTime()) ? at : date.toLocaleString();
}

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
    presence,
    last_writers,
}: Props) {
    const me = usePage<SharedProps>().props.auth.user;
    const [path, setPath] = useState<string | null>(selected);
    const [content, setContent] = useState('');
    const [version, setVersion] = useState<string | null>(null);
    const [dirty, setDirty] = useState(false);
    const [binary, setBinary] = useState(false);
    const [loading, setLoading] = useState(false);
    const [loadError, setLoadError] = useState<string | null>(null);
    const [retry, setRetry] = useState(0);
    // The stale-write conflict: set when the server refuses a save because the
    // file changed on disk since it was opened. The dirty buffer stays
    // intact until the person picks reload or overwrite.
    const [conflict, setConflict] = useState<Conflict | null>(null);
    const [conflictedPaths, setConflictedPaths] = useState<string[]>([]);
    const [overwriteFor, setOverwriteFor] = useState<string | null>(null);
    const [actionError, setActionError] = useState<string | null>(null);
    const [saving, setSaving] = useState(false);
    const [renameTo, setRenameTo] = useState(path ?? '');
    const [newPathInput, setNewPathInput] = useState('');
    const [confirmDelete, setConfirmDelete] = useState(false);
    // Unsaved-guard dialogs: switching files in-app, and leaving via a tab or
    // link, both ask before discarding the dirty buffer (beforeunload covers
    // full page unloads).
    const [confirmSwitch, setConfirmSwitch] = useState<string | null>(null);
    const [confirmLeave, setConfirmLeave] = useState<string | null>(null);
    const allowNavigation = useRef(false);
    const [consoleRefreshFailed, setConsoleRefreshFailed] = useState(false);

    // The rebase-conflict resolution panel: which conflicted file is open, its
    // sides/hunks from the server, and the free-edit buffer.
    const [resolvingPath, setResolvingPath] = useState<string | null>(null);
    const [detail, setDetail] = useState<ConflictDetail | null>(null);
    const [resolveError, setResolveError] = useState<string | null>(null);
    const [resolving, setResolving] = useState(false);
    const [editMode, setEditMode] = useState(false);
    const [editText, setEditText] = useState('');
    // The raw marker file as loaded, so the guard can tell an edited
    // resolution buffer from an untouched one.
    const [rawEditText, setRawEditText] = useState('');

    // Presence: heartbeat every 10s and poll the viewer list; a failed
    // heartbeat or poll is graceful — the viewer just expires server-side.
    const [viewers, setViewers] = useState<Viewer[]>(presence);

    useEffect(() => setViewers(presence), [presence]);

    useEffect(() => {
        let cancelled = false;

        const tick = async () => {
            try {
                await fetch(`/change-requests/${change_request.id}/files/presence`, {
                    method: 'POST',
                    headers: { Accept: 'application/json', 'X-XSRF-TOKEN': csrfToken() },
                });
            } catch {
                // A failed heartbeat just lets the viewer expire.
            }

            if (cancelled) {
                return;
            }

            try {
                const response = await fetch(`/change-requests/${change_request.id}/files/presence`, {
                    headers: { Accept: 'application/json', 'X-XSRF-TOKEN': csrfToken() },
                });

                if (response.ok) {
                    const data = (await response.json()) as { viewers?: Viewer[] };

                    if (!cancelled) {
                        setViewers(data.viewers ?? []);
                    }
                }
            } catch {
                // Keep the last known viewers.
            }
        };

        void tick();

        const timer = setInterval(() => void tick(), 10_000);

        return () => {
            cancelled = true;
            clearInterval(timer);
        };
    }, [change_request.id]);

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

    // Load the selected file's contents from the content endpoint, keeping
    // the content version the save guard checks against.
    useEffect(() => {
        if (!path) {
            setContent('');
            setVersion(null);
            setBinary(false);
            return;
        }

        if (selectedFile && (!selectedFile.is_text || selectedFile.size >= 1_000_000)) {
            setBinary(true);
            setContent('');
            setVersion(null);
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
            .then((data: { content: string; version: string | null }) => {
                setContent(data.content);
                setVersion(data.version);
            })
            .catch((error: Error) => {
                setContent('');
                setVersion(null);
                setLoadError(error.message);
            })
            .finally(() => setLoading(false));
    }, [path, files, retry]);

    useEffect(() => setRenameTo(path ?? ''), [path]);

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

    // The unsaved-changes guard covers both buffers: the editor's dirty flag
    // and an edited resolution buffer in the conflict panel.
    const resolveDirty = editMode && editText !== rawEditText;
    const guardDirty = dirty || resolveDirty;

    useEffect(() => {
        if (!guardDirty) {
            return;
        }

        const warn = (event: BeforeUnloadEvent) => {
            event.preventDefault();
        };

        window.addEventListener('beforeunload', warn);

        return () => window.removeEventListener('beforeunload', warn);
    }, [guardDirty]);

    // In-app navigation (tabs, links) while a buffer is dirty asks first.
    useEffect(() => {
        if (!guardDirty) {
            return;
        }

        return router.on('before', (event) => {
            // The guard covers navigation only: the fetch-based file actions
            // below are not leaving the page, so they must not be blocked.
            if (allowNavigation.current || event.detail.visit.method !== 'get') {
                return;
            }

            event.preventDefault();
            setConfirmLeave(event.detail.visit.url.href);
        });
    }, [guardDirty]);

    const isChanged = (file: WorktreeFile) => changed.some((line) => line.endsWith(file.path));
    const isConflicted = (file: WorktreeFile) => conflicts.includes(file.path);
    const isStale = (file: WorktreeFile) => conflictedPaths.includes(file.path);

    const filesUrl = (target: string | null) =>
        `/change-requests/${change_request.id}/files${target ? `?path=${target.replaceAll('/', '%2F')}` : ''}`;

    // Visits the files page in place so the tree, changed list, presence and
    // last-writer props refresh without losing the editor's state.
    const refreshFiles = (target: string | null) => {
        allowNavigation.current = true;
        router.visit(filesUrl(target), {
            preserveState: true,
            preserveScroll: true,
            onFinish: () => {
                allowNavigation.current = false;
            },
        });
    };

    const markStale = (target: string) => {
        setConflictedPaths((paths) => (paths.includes(target) ? paths : [...paths, target]));
    };

    const clearStale = (target: string) => {
        setConflictedPaths((paths) => paths.filter((candidate) => candidate !== target));
    };

    // Reload latest: discard the local buffer and load the current on-disk
    // content at its current version.
    const reloadLatest = () => {
        setConflict(null);
        setActionError(null);
        setDirty(false);
        setRetry((current) => current + 1);
    };

    const save = async () => {
        if (!path || binary || !dirty || saving) {
            return;
        }

        setSaving(true);
        setActionError(null);

        try {
            const { status, ok, body } = await postJson(`/change-requests/${change_request.id}/files/save`, {
                path,
                content,
                version,
            });

            if (ok && body?.saved) {
                setVersion(typeof body.version === 'string' ? body.version : null);
                setDirty(false);
                setConflict(null);
                clearStale(path);
                refreshFiles(path);
            } else if (status === 409 && body?.conflict) {
                setConflict({
                    path: typeof body.path === 'string' ? body.path : path,
                    message: String(body.message ?? 'the file changed on disk'),
                    current_version: typeof body.current_version === 'string' ? body.current_version : null,
                });
                markStale(path);
            } else {
                setActionError(String(body?.message ?? `save failed (${status})`));
            }
        } catch {
            setActionError('save failed — the request did not reach the server');
        } finally {
            setSaving(false);
        }
    };

    // Overwrite with my version: the explicit second confirmation sends the
    // current version from the refusal, replacing the newer on-disk content.
    const overwrite = async () => {
        if (!path || !conflict) {
            return;
        }

        setSaving(true);
        setOverwriteFor(null);

        try {
            const { status, ok, body } = await postJson(`/change-requests/${change_request.id}/files/save`, {
                path,
                content,
                version: conflict.current_version,
            });

            if (ok && body?.saved) {
                setVersion(typeof body.version === 'string' ? body.version : null);
                setDirty(false);
                setConflict(null);
                clearStale(path);
                refreshFiles(path);
            } else if (status === 409 && body?.conflict) {
                // It changed again between the refusal and the overwrite.
                setConflict({
                    path,
                    message: String(body.message ?? 'the file changed on disk again'),
                    current_version: typeof body.current_version === 'string' ? body.current_version : null,
                });
            } else {
                setActionError(String(body?.message ?? `overwrite failed (${status})`));
            }
        } catch {
            setActionError('overwrite failed — the request did not reach the server');
        } finally {
            setSaving(false);
        }
    };

    const rename = async () => {
        if (!path || !renameTo || renameTo === path || saving) {
            return;
        }

        setSaving(true);
        setActionError(null);

        try {
            const { status, ok, body } = await postJson(`/change-requests/${change_request.id}/files/rename`, {
                path,
                new_path: renameTo,
                version,
            });

            if (ok && body?.renamed) {
                const target = String(body.path);
                clearStale(path);
                setConflict(null);
                setDirty(false);
                setPath(target);
                setVersion(typeof body.version === 'string' ? body.version : null);
                refreshFiles(target);
            } else if (status === 409 && body?.conflict) {
                markStale(path);
                setActionError(String(body.message ?? 'the file changed on disk'));
            } else {
                setActionError(String(body?.message ?? `rename failed (${status})`));
            }
        } catch {
            setActionError('rename failed — the request did not reach the server');
        } finally {
            setSaving(false);
        }
    };

    const removeFile = async () => {
        if (!path || saving) {
            return;
        }

        setSaving(true);
        setConfirmDelete(false);
        setActionError(null);

        try {
            const { status, ok, body } = await postJson(`/change-requests/${change_request.id}/files/delete`, {
                path,
                version,
            });

            if (ok && body?.deleted) {
                clearStale(path);
                setConflict(null);
                setPath(null);
                setContent('');
                setVersion(null);
                setDirty(false);
                refreshFiles(null);
            } else if (status === 409 && body?.conflict) {
                markStale(path);
                setActionError(String(body.message ?? 'the file changed on disk'));
            } else {
                setActionError(String(body?.message ?? `delete failed (${status})`));
            }
        } catch {
            setActionError('delete failed — the request did not reach the server');
        } finally {
            setSaving(false);
        }
    };

    const createFile = async () => {
        if (!newPathInput || saving) {
            return;
        }

        setSaving(true);
        setActionError(null);

        try {
            const { status, ok, body } = await postJson(`/change-requests/${change_request.id}/files/new`, {
                path: newPathInput,
            });

            if (ok && body?.created) {
                const target = String(body.path);
                setNewPathInput('');
                setConflict(null);
                setDirty(false);
                setPath(target);
                setVersion(typeof body.version === 'string' ? body.version : null);
                refreshFiles(target);
            } else if (status === 409) {
                setActionError(String(body?.message ?? 'that path already exists'));
            } else {
                setActionError(String(body?.message ?? `create failed (${status})`));
            }
        } catch {
            setActionError('create failed — the request did not reach the server');
        } finally {
            setSaving(false);
        }
    };

    const switchTo = (target: string) => {
        if (guardDirty && target !== path) {
            setConfirmSwitch(target);
            return;
        }

        setConflict(null);
        setPath(target);
        setDirty(false);
    };

    // Base64 of the exact UTF-8 bytes, so a staged edit keeps its trailing
    // newline — plain string fields are trimmed by the framework.
    const encodeContent = (text: string) => {
        const bytes = new TextEncoder().encode(text);
        let binary = '';

        for (const byte of bytes) {
            binary += String.fromCharCode(byte);
        }

        return btoa(binary);
    };

    // Opens the resolution panel for one conflicted path and loads its sides
    // and hunks; the raw marker file pre-fills the free-edit buffer.
    const openResolution = async (target: string) => {
        setResolvingPath(target);
        setDetail(null);
        setResolveError(null);
        setEditMode(false);

        try {
            const response = await fetch(
                `/change-requests/${change_request.id}/files/conflict?path=${encodeURIComponent(target)}`,
                { headers: { Accept: 'application/json' } },
            );
            const body = await response.json().catch(() => null);

            if (!response.ok) {
                setResolveError(String(body?.message ?? `could not load the conflict (${response.status})`));
                return;
            }

            setDetail(body as ConflictDetail);

            const raw = await fetch(
                `/change-requests/${change_request.id}/files/content?path=${encodeURIComponent(target)}`,
                { headers: { Accept: 'application/json' } },
            );

            if (raw.ok) {
                const data = (await raw.json()) as { content?: string };
                setEditText(data.content ?? '');
                setRawEditText(data.content ?? '');
            }
        } catch {
            setResolveError('could not reach the server');
        }
    };

    // Stages one resolution (ours / theirs / both / edit) and returns to
    // the conflict list, which the reload shrinks.
    const doResolve = async (resolution: string, contentB64?: string) => {
        if (!resolvingPath || resolving) {
            return;
        }

        setResolving(true);
        setResolveError(null);

        try {
            const payload: Record<string, unknown> = { path: resolvingPath, resolution };

            if (contentB64) {
                payload.content_b64 = contentB64;
            }

            const { status, ok, body } = await postJson(`/change-requests/${change_request.id}/files/resolve`, payload);

            if (ok && body?.resolved) {
                setResolvingPath(null);
                setDetail(null);
                setEditMode(false);
                refreshFiles(path);
            } else {
                setResolveError(String(body?.message ?? `resolve failed (${status})`));
            }
        } catch {
            setResolveError('resolve failed — the request did not reach the server');
        } finally {
            setResolving(false);
        }
    };

    const lastWriter = path ? last_writers[path] : undefined;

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
            {viewers.length > 0 && (
                <p className="mt-1 font-mono text-xs text-kiln-muted" aria-live="polite">
                    viewing:{' '}
                    {viewers.map((viewer) => (viewer.id === me?.id ? `${viewer.name} (you)` : viewer.name)).join(', ')}
                </p>
            )}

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
                <section className="mt-4 rounded-lg border border-ember/40 bg-kiln-surface p-4" aria-live="polite">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-ember-bright">rebase in progress</h2>
                    <p className="mt-1 text-sm text-kiln-dim">
                        The branch is rebasing onto {change_request.base_branch} and waiting on {conflicts.length}{' '}
                        conflicted {conflicts.length === 1 ? 'file' : 'files'}. Resolve each one, then continue the
                        rebase.
                    </p>
                    {conflicts.length > 0 && (
                        <ul className="mt-2 space-y-1">
                            {conflicts.map((conflicted) => (
                                <li key={conflicted}>
                                    <button
                                        type="button"
                                        onClick={() => void openResolution(conflicted)}
                                        aria-label={`resolve the conflict in ${conflicted}`}
                                        aria-current={resolvingPath === conflicted ? true : undefined}
                                        className="flex w-full items-center rounded px-2 py-1 text-left hover:bg-kiln-surface2"
                                    >
                                        <span className="mr-2 text-kiln-danger" aria-hidden="true">
                                            ●
                                        </span>
                                        <span className="break-all font-mono text-xs text-ember-bright">
                                            {conflicted}
                                        </span>
                                        <span className="ml-2 font-mono text-[10px] uppercase tracking-wider text-kiln-muted">
                                            resolve
                                        </span>
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                    <div className="mt-3 flex flex-wrap gap-2">
                        <Form action={`/change-requests/${change_request.id}/rebases/continue`} method="post">
                            {({ processing }) => (
                                <Button
                                    type="submit"
                                    processing={processing}
                                    disabled={conflicts.length > 0}
                                    title={
                                        conflicts.length > 0
                                            ? 'resolve every conflicted file before continuing'
                                            : undefined
                                    }
                                    className="px-4 py-1.5 font-mono text-xs font-medium"
                                >
                                    Continue rebase
                                    {conflicts.length > 0 ? ` (${conflicts.length} left)` : ''}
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

            {resolvingPath && (
                <section
                    className="mt-4 rounded-lg border border-ember/40 bg-kiln-surface p-4"
                    aria-label={`resolve the conflict in ${resolvingPath}`}
                >
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <h2 className="break-all font-mono text-xs uppercase tracking-wider text-ember-bright">
                            resolve {resolvingPath}
                        </h2>
                        <Button
                            variant="ghost"
                            className="px-2 py-1 font-mono text-xs"
                            onClick={() => {
                                setResolvingPath(null);
                                setDetail(null);
                                setResolveError(null);
                                setEditMode(false);
                            }}
                        >
                            close
                        </Button>
                    </div>
                    {resolveError && (
                        <div className="mt-2">
                            <Alert tone="danger" title="could not resolve">
                                <p className="text-sm">{resolveError}</p>
                            </Alert>
                        </div>
                    )}
                    {!detail && !resolveError && <p className="mt-2 text-sm text-kiln-dim">loading the sides…</p>}
                    {detail?.binary && (
                        <div className="mt-2">
                            <p className="text-sm text-kiln-dim">
                                This is a binary file — pick one side; there is nothing to merge by hand.
                            </p>
                            <div className="mt-3 flex flex-wrap gap-2">
                                <Button
                                    className="px-3 py-1.5 font-mono text-xs"
                                    disabled={resolving}
                                    onClick={() => void doResolve('ours')}
                                >
                                    keep current (ours)
                                </Button>
                                <Button
                                    variant="secondary"
                                    className="px-3 py-1.5 font-mono text-xs"
                                    disabled={resolving}
                                    onClick={() => void doResolve('theirs')}
                                >
                                    take incoming (theirs)
                                </Button>
                            </div>
                        </div>
                    )}
                    {detail && !detail.binary && (
                        <div className="mt-2">
                            {detail.hunks.length === 0 && (
                                <p className="text-sm text-kiln-dim">
                                    No conflict markers left in the file — pick a side or stage an edit.
                                </p>
                            )}
                            {detail.hunks.map((hunk, index) => (
                                <div key={index} className="mt-3 grid gap-2 md:grid-cols-2">
                                    <div>
                                        <p className="font-mono text-[10px] uppercase tracking-wider text-kiln-muted">
                                            current (ours)
                                        </p>
                                        <pre className="mt-1 max-h-40 overflow-auto whitespace-pre-wrap rounded bg-kiln-surface2 p-2 font-mono text-xs text-kiln-text">
                                            {hunk.ours}
                                        </pre>
                                    </div>
                                    <div>
                                        <p className="font-mono text-[10px] uppercase tracking-wider text-kiln-muted">
                                            incoming (theirs)
                                        </p>
                                        <pre className="mt-1 max-h-40 overflow-auto whitespace-pre-wrap rounded bg-kiln-surface2 p-2 font-mono text-xs text-kiln-text">
                                            {hunk.theirs}
                                        </pre>
                                    </div>
                                </div>
                            ))}
                            <div className="mt-3 flex flex-wrap gap-2">
                                <Button
                                    className="px-3 py-1.5 font-mono text-xs"
                                    disabled={resolving}
                                    onClick={() => void doResolve('ours')}
                                >
                                    accept current (ours)
                                </Button>
                                <Button
                                    variant="secondary"
                                    className="px-3 py-1.5 font-mono text-xs"
                                    disabled={resolving}
                                    onClick={() => void doResolve('theirs')}
                                >
                                    accept incoming (theirs)
                                </Button>
                                <Button
                                    variant="secondary"
                                    className="px-3 py-1.5 font-mono text-xs"
                                    disabled={resolving}
                                    onClick={() => void doResolve('both')}
                                >
                                    accept both
                                </Button>
                                <Button
                                    variant="ghost"
                                    className="px-3 py-1.5 font-mono text-xs"
                                    disabled={resolving}
                                    onClick={() => setEditMode((current) => !current)}
                                    aria-expanded={editMode}
                                >
                                    edit the resolved content
                                </Button>
                            </div>
                            {editMode && (
                                <div className="mt-3">
                                    <label
                                        htmlFor="resolve-edit"
                                        className="font-mono text-[10px] uppercase tracking-wider text-kiln-muted"
                                    >
                                        resolved content — staging it marks {resolvingPath} resolved
                                    </label>
                                    <textarea
                                        id="resolve-edit"
                                        value={editText}
                                        onChange={(event) => setEditText(event.target.value)}
                                        rows={12}
                                        spellCheck={false}
                                        className="mt-1 w-full rounded-md border border-kiln-border bg-kiln-surface2 p-2 font-mono text-xs text-kiln-text"
                                    />
                                    <div className="mt-2 flex flex-wrap items-center gap-2">
                                        <Button
                                            className="px-3 py-1.5 font-mono text-xs"
                                            disabled={resolving}
                                            onClick={() => void doResolve('edit', encodeContent(editText))}
                                        >
                                            stage this edit
                                        </Button>
                                        <p className="font-mono text-[10px] text-kiln-muted">
                                            advanced fallback: the file also opens in the editor below with its raw
                                            markers
                                        </p>
                                    </div>
                                </div>
                            )}
                        </div>
                    )}
                </section>
            )}

            {actionError && (
                <div className="mt-4">
                    <Alert tone="danger" title="refused">
                        <p className="text-sm">{actionError}</p>
                        <div className="mt-2">
                            <Button variant="secondary" className="px-3 py-1 font-mono text-xs" onClick={reloadLatest}>
                                Reload latest
                            </Button>
                        </div>
                    </Alert>
                </div>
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
                                                    aria-label={
                                                        isStale(file)
                                                            ? `${name} — changed on disk since it was opened`
                                                            : name
                                                    }
                                                    onClick={() => switchTo(file.path)}
                                                    className={`w-full truncate rounded px-2 py-1 text-left font-mono text-xs ${
                                                        path === file.path
                                                            ? 'bg-kiln-surface2 text-ember-bright'
                                                            : 'text-kiln-dim hover:text-kiln-text'
                                                    }`}
                                                >
                                                    {isConflicted(file) ? (
                                                        <span className="mr-1 text-kiln-danger">●</span>
                                                    ) : isStale(file) ? (
                                                        <span className="mr-1 text-kiln-danger" aria-hidden="true">
                                                            ▲
                                                        </span>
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
                            <div className="space-y-1">
                                <FormField
                                    name="new_path"
                                    label="New path"
                                    value={renameTo}
                                    onChange={(event) => setRenameTo(event.target.value)}
                                    className="[&_input]:rounded [&_input]:border-kiln-border [&_input]:bg-kiln-surface2 [&_input]:px-2 [&_input]:py-1 [&_input]:font-mono [&_input]:text-xs"
                                />
                                <Button
                                    variant="secondary"
                                    className="px-2 py-1 font-mono text-xs"
                                    onClick={rename}
                                    disabled={saving || !renameTo || renameTo === path}
                                >
                                    rename
                                </Button>
                            </div>

                            <Button
                                variant="ghost"
                                className="font-mono text-xs"
                                onClick={() => setConfirmDelete(true)}
                                disabled={saving}
                            >
                                delete file
                            </Button>
                        </div>
                    )}

                    <div className="mt-3 flex gap-1">
                        <FormField
                            name="path"
                            label="New file path"
                            placeholder="new/file.txt"
                            value={newPathInput}
                            onChange={(event) => setNewPathInput(event.target.value)}
                            onKeyDown={(event) => {
                                if (event.key === 'Enter') {
                                    event.preventDefault();
                                    void createFile();
                                }
                            }}
                            className="min-w-0 flex-1 [&_input]:rounded [&_input]:border-kiln-border [&_input]:bg-kiln-surface2 [&_input]:px-2 [&_input]:py-1 [&_input]:font-mono [&_input]:text-xs"
                        />
                        <Button
                            variant="secondary"
                            aria-label="new file"
                            className="px-2 py-1 text-xs"
                            onClick={() => void createFile()}
                            disabled={saving || !newPathInput}
                        >
                            +
                        </Button>
                    </div>
                </aside>

                {/* The editor */}
                <section className="min-w-0 rounded-lg border border-kiln-border bg-kiln-surface">
                    <header className="flex flex-wrap items-center justify-between gap-2 border-b border-kiln-border px-4 py-2">
                        <span className="min-w-0 truncate font-mono text-xs text-kiln-dim">
                            {path ?? 'no file selected'}
                        </span>
                        <span className="flex shrink-0 items-center gap-2 font-mono text-xs">
                            {lastWriter && (
                                <span className="text-kiln-muted">
                                    last edited by {lastWriter.writer} at {formatTime(lastWriter.at)}
                                </span>
                            )}
                            {dirty && <span className="text-ember">unsaved</span>}
                        </span>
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

                    {/* Save: writes to the worktree with the version the editor
                        loaded; a stale version is refused inline and the dirty
                        buffer survives until reload or overwrite. Commit is a
                        separate, explicit action. */}
                    <div className="border-t border-kiln-border px-4 py-3">
                        {conflict && conflict.path === path && (
                            <Alert tone="danger" title="changed on disk" className="mb-3">
                                <p className="text-sm">{conflict.message}</p>
                                <p className="mt-1 font-mono text-xs text-kiln-dim">
                                    current version: {conflict.current_version ?? 'gone'}
                                </p>
                                <div className="mt-2 flex flex-wrap gap-2">
                                    <Button
                                        variant="secondary"
                                        className="px-3 py-1 font-mono text-xs"
                                        onClick={reloadLatest}
                                    >
                                        Reload latest
                                    </Button>
                                    <Button
                                        variant="secondary"
                                        className="px-3 py-1 font-mono text-xs"
                                        onClick={() => setOverwriteFor(conflict.path)}
                                    >
                                        Overwrite with my version
                                    </Button>
                                </div>
                            </Alert>
                        )}
                        <Button
                            onClick={() => void save()}
                            processing={saving}
                            disabled={!path || binary || !dirty || saving}
                            className="px-3 py-1.5 font-mono text-xs font-medium"
                        >
                            Save to worktree
                        </Button>
                    </div>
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
                        setConflict(null);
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
            <ConfirmDialog
                open={overwriteFor !== null}
                title={`Overwrite ${overwriteFor ?? ''}?`}
                body="Your version replaces the current content on disk. The newer change is lost from the worktree — it stays in git history if it was committed."
                confirmLabel="overwrite with my version"
                cancelLabel="keep the current version"
                danger
                onConfirm={() => void overwrite()}
                onCancel={() => setOverwriteFor(null)}
            />
            <ConfirmDialog
                open={confirmDelete}
                title={`Delete ${path ?? ''}?`}
                body="Removes the file from the worktree on the next commit; the file stays in git history. This cannot be undone."
                confirmLabel="delete file"
                cancelLabel="keep the file"
                danger
                onConfirm={() => void removeFile()}
                onCancel={() => setConfirmDelete(false)}
            />
        </div>
    );
}
