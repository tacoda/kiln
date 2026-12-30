import { router, usePage } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState } from 'react';

import { useFocusTrap } from '../lib/focus';

type PaletteRepository = { id: number; name: string; code: string; history: string };
type PaletteChangeRequest = { id: number; number: number; title: string; repository: { name: string } };
type PaletteRun = {
    id: number;
    branch: string;
    status: string;
    trigger: string;
    repository: { id: number; name: string };
};

type PaletteAction = { label: string; method: string; href: string };

type PaletteProps = {
    auth: { user: { name: string } | null };
    palette: {
        repositories: PaletteRepository[];
        change_requests: PaletteChangeRequest[];
        runs: PaletteRun[];
        sample_action: PaletteAction | null;
    };
};

/// A destination is a navigation by default; one with a `method` is an action
/// that fires a request (the sample POSTs instead of navigating).
type Destination = { label: string; hint: string; href: string; method?: string };

/// The command palette: ⌘K (or Ctrl-K) opens it anywhere as a modal dialog
/// with focus trapped inside; arrows move the selection through
/// aria-activedescendant, Enter goes, Escape closes and returns focus to the
/// opener. Power users never touch the mouse.
export function CommandPalette() {
    const { auth, palette } = usePage<PaletteProps>().props;
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const [selected, setSelected] = useState(0);
    const inputRef = useRef<HTMLInputElement>(null);
    const dialogRef = useRef<HTMLDivElement>(null);

    // Focus rules (Tab trap, Escape, focus return to the element focused
    // before ⌘K) come entirely from useFocusTrap. It is declared before the
    // open-effect below so it captures the opener before that effect moves
    // focus into the input.
    useFocusTrap({ active: open, onClose: () => setOpen(false), containerRef: dialogRef });

    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
                event.preventDefault();
                setOpen((wasOpen) => !wasOpen);
            } else if (event.key === 'Escape') {
                setOpen(false);
            }
        };

        window.addEventListener('keydown', onKey);
        return () => window.removeEventListener('keydown', onKey);
    }, []);

    useEffect(() => {
        if (open) {
            setQuery('');
            setSelected(0);
            inputRef.current?.focus();
        }
    }, [open]);

    // Modal semantics: while the palette is open, the page behind it is
    // hidden from assistive technology (and from role queries) and made
    // inert, so keyboard and screen-reader focus stay inside the dialog.
    useEffect(() => {
        const shell = document.getElementById('app')?.firstElementChild;
        const background = shell ? Array.from(shell.querySelectorAll(':scope > aside, :scope > main')) : [];

        if (open) {
            for (const element of background) {
                element.setAttribute('aria-hidden', 'true');
                element.setAttribute('inert', '');
            }
        }

        return () => {
            for (const element of background) {
                element.removeAttribute('aria-hidden');
                element.removeAttribute('inert');
            }
        };
    }, [open]);

    const destinations = useMemo<Destination[]>(() => {
        if (!auth.user) {
            return [];
        }

        return [
            { label: 'home', hint: 'the dashboard', href: '/' },
            { label: 'search the logs', hint: 'sessions, run logs, the console', href: '/search' },
            { label: 'sessions', hint: "every agent session's transcript", href: '/sessions' },
            { label: 'notifications', hint: 'what the kiln is telling you', href: '/notifications' },
            { label: 'settings', hint: 'providers, agents, git token', href: '/settings' },
            { label: 'create a repository', hint: 'new or imported', href: '/repositories/new' },
            // The one-click sample is an action, not a page: it POSTs
            // /sample-repository and lands on the run it started.
            ...(palette.sample_action
                ? [
                      {
                          label: palette.sample_action.label,
                          hint: 'seed a sample repository and watch a run pass',
                          href: palette.sample_action.href,
                          method: palette.sample_action.method,
                      },
                  ]
                : []),
            ...palette.repositories.flatMap((repository) => [
                {
                    label: repository.name,
                    hint: 'repository — what is live where',
                    href: `/repositories/${repository.id}?tab=runs`,
                },
                {
                    label: `${repository.name} · run a workflow`,
                    hint: 'the declared workflows, by hand or on a schedule',
                    href: `/repositories/${repository.id}?tab=workflows`,
                },
                {
                    label: `${repository.name} · code`,
                    hint: 'browse the tree, read a file on a branch',
                    href: repository.code,
                },
                {
                    label: `${repository.name} · history`,
                    hint: 'every commit, who made it and when',
                    href: repository.history,
                },
            ]),
            ...palette.change_requests.flatMap((change_request) => [
                {
                    label: `#${change_request.number} ${change_request.title}`,
                    hint: `${change_request.repository.name} · open change — rebase, land, dispatch`,
                    href: `/change-requests/${change_request.id}`,
                },
                {
                    label: `#${change_request.number} · the diff`,
                    hint: `${change_request.repository.name} · comment on its lines`,
                    href: `/change-requests/${change_request.id}/diff`,
                },
                {
                    label: `#${change_request.number} · the worktree`,
                    hint: `${change_request.repository.name} · edit, commit, the console`,
                    href: `/change-requests/${change_request.id}/files`,
                },
            ]),
            ...palette.runs.map((run) => ({
                label: `run #${run.id}`,
                hint: `${run.repository.name} · ${run.branch} · ${run.status}${run.trigger !== 'push' ? ` · ${run.trigger}` : ''} — re-run, agents`,
                href: `/builds/${run.id}`,
            })),
        ];
    }, [auth.user, palette]);

    const filtered = useMemo(() => {
        const needle = query.trim().toLowerCase();

        if (!needle) {
            return destinations;
        }

        return destinations.filter(
            (destination) =>
                destination.label.toLowerCase().includes(needle) || destination.hint.toLowerCase().includes(needle),
        );
    }, [destinations, query]);

    const go = (destination: Destination) => {
        setOpen(false);
        if (destination.method === 'post') {
            router.post(destination.href);
        } else {
            router.visit(destination.href);
        }
    };

    if (!open) {
        return null;
    }

    return (
        <div
            className="fixed inset-0 z-50 flex items-start justify-center bg-black/70 px-4 pt-24"
            onClick={() => setOpen(false)}
        >
            <div
                ref={dialogRef}
                role="dialog"
                aria-modal="true"
                aria-label="command palette"
                className="w-full max-w-lg overflow-hidden rounded-lg border border-kiln-border-bright bg-kiln-surface shadow-2xl shadow-black"
                onClick={(event) => event.stopPropagation()}
            >
                <input
                    ref={inputRef}
                    role="combobox"
                    aria-expanded="true"
                    aria-controls="palette-listbox"
                    aria-activedescendant={filtered[selected] ? `palette-option-${selected}` : undefined}
                    value={query}
                    onChange={(event) => {
                        setQuery(event.target.value);
                        setSelected(0);
                    }}
                    onKeyDown={(event) => {
                        if (event.key === 'ArrowDown') {
                            event.preventDefault();
                            setSelected((index) => Math.min(index + 1, filtered.length - 1));
                        } else if (event.key === 'ArrowUp') {
                            event.preventDefault();
                            setSelected((index) => Math.max(index - 1, 0));
                        } else if (event.key === 'Enter' && filtered[selected]) {
                            go(filtered[selected]);
                        }
                    }}
                    aria-label="command palette"
                    placeholder="where to? — places, repositories, changes, runs"
                    className="w-full border-b border-kiln-border bg-transparent px-4 py-3 font-mono text-sm text-kiln-text outline-none placeholder:text-kiln-muted"
                />
                <ul
                    role="listbox"
                    id="palette-listbox"
                    aria-label="destinations"
                    className="max-h-80 overflow-y-auto py-1"
                >
                    {filtered.length === 0 && (
                        <li className="px-4 py-3 font-mono text-xs text-kiln-muted">
                            nothing in the kiln by that name
                        </li>
                    )}
                    {filtered.map((destination, index) => (
                        <li
                            key={destination.href + destination.label}
                            role="option"
                            id={`palette-option-${index}`}
                            aria-selected={index === selected}
                        >
                            <button
                                type="button"
                                onMouseEnter={() => setSelected(index)}
                                onClick={() => go(destination)}
                                className={`flex w-full items-baseline gap-2 px-4 py-2 text-left ${
                                    index === selected ? 'bg-kiln-surface2' : ''
                                }`}
                            >
                                <span className="font-mono text-sm text-ember-bright">{destination.label}</span>
                                <span className="font-mono text-[10px] text-kiln-muted">{destination.hint}</span>
                            </button>
                        </li>
                    ))}
                </ul>
            </div>
        </div>
    );
}
