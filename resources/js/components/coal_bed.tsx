import { ScrollX } from './scroll_x';

// The coal bed: a repository's recent history as a horizontal strip of
// embers — one per firing, glowing by result and cooling with age.
export type Ember = {
    id: number;
    status: string;
    title: string;
};

const emberColor = (status: string) =>
    status === 'succeeded'
        ? 'var(--color-ember)'
        : status === 'failed'
          ? 'var(--color-kiln-danger)'
          : 'var(--color-kiln-muted)';

const LEGEND = [
    { status: 'succeeded', label: 'passed', color: 'var(--color-ember)' },
    { status: 'failed', label: 'failed', color: 'var(--color-kiln-danger)' },
    { status: 'other', label: 'other', color: 'var(--color-kiln-muted)' },
];

export function CoalBed({ embers }: { embers: Ember[] }) {
    if (embers.length === 0) {
        return (
            <div className="rounded-lg border border-kiln-border bg-kiln-surface px-4 py-3 font-mono text-xs text-kiln-muted">
                a cold kiln — no runs yet
            </div>
        );
    }

    return (
        <div className="rounded-lg border border-kiln-border bg-kiln-surface px-3 py-2">
            <ScrollX>
                <div role="list" aria-label="recent firings" className="flex w-fit min-w-full items-end gap-1.5">
                    {embers.map((ember, index) => {
                        const age = embers.length - index;
                        const glow = Math.max(0.25, 1 - age * 0.09);
                        const size = 6 + glow * 8;
                        const color = emberColor(ember.status);

                        return (
                            <a
                                key={ember.id}
                                role="listitem"
                                href={`/builds/${ember.id}`}
                                title={`run #${ember.id} — ${ember.status}`}
                                aria-label={`run #${ember.id}, ${ember.status}: ${ember.title}`}
                                className="group relative flex flex-col items-center justify-end rounded focus-visible:outline-2"
                                style={{ minWidth: size + 10 }}
                            >
                                <span
                                    aria-hidden="true"
                                    className="rounded-full transition-transform group-hover:scale-125 group-focus-visible:scale-125"
                                    style={{
                                        width: size,
                                        height: size,
                                        background: color,
                                        opacity: glow,
                                        boxShadow: `0 0 ${size}px ${color}`,
                                    }}
                                />
                                {/* readable label, visible without hovering */}
                                <span className="mt-1 font-mono text-[10px] text-kiln-muted">#{ember.id}</span>
                            </a>
                        );
                    })}
                </div>
            </ScrollX>
            <ul
                aria-label="ember legend"
                className="mt-2 flex flex-wrap gap-x-4 gap-y-1 border-t border-kiln-border pt-2"
            >
                {LEGEND.map((entry) => (
                    <li key={entry.status} className="flex items-center gap-1.5 font-mono text-[10px] text-kiln-muted">
                        <span
                            aria-hidden="true"
                            className="inline-block h-2 w-2 rounded-full"
                            style={{ background: entry.color }}
                        />
                        {entry.label}
                    </li>
                ))}
            </ul>
        </div>
    );
}
