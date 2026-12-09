import { Link } from '@inertiajs/react';

type Load = {
    id: number;
    number: number;
    title: string;
    head_branch: string;
};

type Firing = {
    id: number;
    branch: string;
    status: string;
};

/// The chamber: a stylized kiln cross-section. Open change requests are the
/// loads sitting on the chamber floor — one glowing when its branch is
/// being fired — and running firings are the fire below.
export function Chamber({ loads, firings }: { loads: Load[]; firings: Firing[] }) {
    const runningBranches = new Set(
        firings.filter((firing) => firing.status === 'running').map((firing) => firing.branch),
    );
    const firingNow = runningBranches.size > 0;

    return (
        <section className="rounded-lg border border-kiln-border bg-kiln-surface px-4 pb-3 pt-3">
            <div className="flex items-baseline justify-between">
                <p className="font-mono text-xs uppercase tracking-wider text-kiln-muted">the chamber</p>
                <p className="font-mono text-[10px] text-kiln-muted">
                    {firingNow ? 'the fire is lit' : 'the fire is cold'} · {loads.length}{' '}
                    {loads.length === 1 ? 'load' : 'loads'}
                </p>
            </div>

            <div className="mt-2 rounded-md border border-kiln-border-bright bg-kiln-bg px-3 pb-0 pt-3">
                {loads.length === 0 ? (
                    <p className="py-4 text-center font-mono text-xs text-kiln-muted">
                        an empty chamber — open a change request to load the kiln
                    </p>
                ) : (
                    <ul className="flex flex-wrap items-end gap-2">
                        {loads.map((load) => {
                            const glowing = runningBranches.has(load.head_branch);

                            return (
                                <li key={load.id}>
                                    <Link
                                        href={`/change-requests/${load.id}`}
                                        title={`#${load.number} ${load.title} — ${load.head_branch}`}
                                        className="block max-w-40 truncate rounded-t-md border border-b-0 px-2.5 py-2 font-mono text-xs"
                                        style={
                                            glowing
                                                ? {
                                                      borderColor: '#b45309',
                                                      background: 'rgba(249, 115, 22, 0.14)',
                                                      color: '#fcd34d',
                                                      boxShadow: '0 0 14px rgba(249, 115, 22, 0.35) inset',
                                                  }
                                                : { borderColor: '#322619', background: '#191411', color: '#b8a89a' }
                                        }
                                    >
                                        #{load.number} {load.title}
                                    </Link>
                                </li>
                            );
                        })}
                    </ul>
                )}

                <div
                    className="mt-3 h-3 rounded-t-sm border-x border-t border-kiln-border"
                    style={
                        firingNow
                            ? {
                                  background:
                                      'radial-gradient(60% 120% at 50% 100%, rgba(249, 115, 22, 0.55), rgba(154, 52, 18, 0.25) 70%, transparent)',
                                  borderTopColor: '#b45309',
                              }
                            : undefined
                    }
                />
            </div>
        </section>
    );
}
