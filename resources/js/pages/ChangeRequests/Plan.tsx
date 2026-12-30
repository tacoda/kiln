import { Link } from '@inertiajs/react';
import { useLayoutEffect, useMemo, useRef, useState } from 'react';

import { ChangeRequestTabs } from '../../components/change_request_tabs';
import { KilnMark } from '../../components/kiln_mark';

type PlanModule = { path: string; room: string; is_text: boolean; size: number };

type Plan = {
    modules: PlanModule[];
    edges: [string, string][];
    changed: string[];
    paths: string[][];
};

type Props = {
    change_request: { id: number; number: number; title: string; head_branch: string };
    repository: { name: string };
    plan: Plan;
};

/// Rooms read left to right like the kiln itself: configuration feeds the
/// models, the http layer pulls everything else in.
const ROOM_ORDER = [
    'config',
    'models',
    'support',
    'services',
    'actions',
    'jobs',
    'workflows',
    'listeners',
    'events',
    'notifications',
    'mail',
    'console',
    'routes',
    'http',
    'tests',
    'crate root',
];

type Line = { x1: number; y1: number; x2: number; y2: number };

/// The change request's code as a floor plan: rooms are directories,
/// modules are the files in them, routes are the `use` and `mod` edges
/// between them. Rooms touched by this change glow.
export default function Plan({ change_request, repository, plan }: Props) {
    const [hovered, setHovered] = useState<string | null>(null);
    const containerRef = useRef<HTMLDivElement>(null);
    const roomRefs = useRef<Record<string, HTMLElement | null>>({});
    const moduleRefs = useRef<Record<string, HTMLElement | null>>({});
    const [roomLines, setRoomLines] = useState<Line[]>([]);
    const [fileLines, setFileLines] = useState<Line[]>([]);

    const rooms = useMemo(() => {
        const grouped = new Map<string, PlanModule[]>();

        for (const module of plan.modules) {
            grouped.set(module.room, [...(grouped.get(module.room) ?? []), module]);
        }

        return [...grouped.entries()].sort(([a], [b]) => {
            const rank = (room: string) => {
                const index = ROOM_ORDER.indexOf(room);
                return index < 0 ? ROOM_ORDER.length : index;
            };

            return rank(a) - rank(b) || a.localeCompare(b);
        });
    }, [plan.modules]);

    const roomOf = useMemo(() => {
        const map = new Map<string, string>();

        for (const module of plan.modules) {
            map.set(module.path, module.room);
        }

        return map;
    }, [plan.modules]);

    useLayoutEffect(() => {
        const measure = () => {
            const base = containerRef.current?.getBoundingClientRect();

            if (!base) {
                return;
            }

            const center = (element: HTMLElement) => {
                const box = element.getBoundingClientRect();
                return { x: box.left - base.left + box.width / 2, y: box.top - base.top + box.height / 2 };
            };

            const roomCounts = new Map<string, number>();

            for (const [from, to] of plan.edges) {
                const fromRoom = roomOf.get(from);
                const toRoom = roomOf.get(to);

                if (!fromRoom || !toRoom || fromRoom === toRoom) {
                    continue;
                }

                roomCounts.set(`${fromRoom}|${toRoom}`, (roomCounts.get(`${fromRoom}|${toRoom}`) ?? 0) + 1);
            }

            setRoomLines(
                [...roomCounts.entries()]
                    .map(([pair]) => pair.split('|'))
                    .flatMap(([from, to]) => {
                        const fromRoom = roomRefs.current[from];
                        const toRoom = roomRefs.current[to];

                        if (!fromRoom || !toRoom) {
                            return [];
                        }

                        const a = center(fromRoom);
                        const b = center(toRoom);
                        return [{ x1: a.x, y1: a.y, x2: b.x, y2: b.y }];
                    }),
            );

            setFileLines(
                plan.edges
                    .filter(([from, to]) => hovered !== null && (from === hovered || to === hovered))
                    .flatMap(([from, to]) => {
                        const a = moduleRefs.current[from];
                        const b = moduleRefs.current[to];

                        if (!a || !b) {
                            return [];
                        }

                        const ca = center(a);
                        const cb = center(b);
                        return [{ x1: ca.x, y1: ca.y, x2: cb.x, y2: cb.y }];
                    }),
            );
        };

        measure();
        window.addEventListener('resize', measure);
        return () => window.removeEventListener('resize', measure);
    }, [rooms, hovered, plan, roomOf]);

    const fileName = (path: string) => path.split('/').pop() ?? path;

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
                    the floor plan
                </h1>
                <p className="min-w-0 break-words font-mono text-xs text-kiln-muted">
                    {repository.name} · {plan.modules.length} modules · {plan.edges.length} routes ·{' '}
                    {plan.changed.length} in this change
                </p>
            </div>

            <ChangeRequestTabs changeRequestId={change_request.id} active="impact" />

            {plan.paths.length > 0 && (
                <section className="mt-6 rounded-lg border border-kiln-border bg-kiln-surface p-4">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                        the routes this change takes
                    </h2>
                    <ul className="mt-2 space-y-1">
                        {plan.paths.map((path, index) => (
                            <li key={index} className="flex flex-wrap items-center gap-x-1 font-mono text-xs">
                                {path.map((step, stepIndex) => {
                                    const touched = plan.changed.includes(step);

                                    return (
                                        <span key={step} className="flex items-center gap-x-1">
                                            {stepIndex > 0 && <span className="text-kiln-muted">→</span>}
                                            <Link
                                                href={`/change-requests/${change_request.id}/files?path=${encodeURIComponent(step)}`}
                                                title={step}
                                                className={`hover:bg-kiln-surface2 ${
                                                    touched ? 'text-ember-bright' : 'text-kiln-dim hover:text-kiln-text'
                                                }`}
                                            >
                                                {fileName(step)}
                                            </Link>
                                        </span>
                                    );
                                })}
                            </li>
                        ))}
                    </ul>
                </section>
            )}

            {plan.modules.length === 0 ? (
                <p className="mt-6 rounded-lg border border-kiln-border bg-kiln-surface p-6 font-mono text-xs text-kiln-muted">
                    no source on the plan yet — commit files to the worktree.
                </p>
            ) : (
                <div ref={containerRef} className="relative mt-6">
                    <svg className="pointer-events-none absolute inset-0 h-full w-full">
                        {roomLines.map((line, index) => (
                            <line
                                key={`r-${index}`}
                                {...line}
                                className="stroke-kiln-border"
                                strokeOpacity={0.6}
                                strokeWidth={1.5}
                            />
                        ))}
                        {fileLines.map((line, index) => (
                            <line key={`f-${index}`} {...line} stroke="#f97316" strokeWidth={2} />
                        ))}
                    </svg>

                    <div className="relative flex flex-wrap items-start gap-4">
                        {rooms.map(([room, modules]) => (
                            <section
                                key={room}
                                ref={(element) => {
                                    roomRefs.current[room] = element;
                                }}
                                className="w-52 rounded-lg border border-kiln-border bg-kiln-surface p-3"
                            >
                                <h2 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">
                                    {room}
                                </h2>
                                <ul className="space-y-0.5">
                                    {modules.map((module) => {
                                        const changed = plan.changed.includes(module.path);

                                        return (
                                            <li key={module.path}>
                                                <div
                                                    ref={(element) => {
                                                        moduleRefs.current[module.path] = element;
                                                    }}
                                                    onMouseEnter={() => setHovered(module.path)}
                                                    onMouseLeave={() => setHovered(null)}
                                                >
                                                    <Link
                                                        href={`/change-requests/${change_request.id}/files?path=${encodeURIComponent(module.path)}`}
                                                        title={module.path}
                                                        className={`block truncate rounded px-2 py-1 font-mono text-xs hover:bg-kiln-surface2 ${
                                                            changed
                                                                ? 'text-ember-bright'
                                                                : 'text-kiln-dim hover:text-kiln-text'
                                                        }`}
                                                    >
                                                        {changed && <span className="mr-1">●</span>}
                                                        {fileName(module.path)}
                                                    </Link>
                                                </div>
                                            </li>
                                        );
                                    })}
                                </ul>
                            </section>
                        ))}
                    </div>
                </div>
            )}

            <p className="mt-4 font-mono text-xs text-kiln-muted">
                hover a module to trace its routes · glowing files are part of this change · click to open it in the
                worktree
            </p>
        </div>
    );
}
