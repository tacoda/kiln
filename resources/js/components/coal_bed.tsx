// The coal bed: a repository's recent history as a horizontal strip of
// embers — one per firing, glowing by result and cooling with age.
export type Ember = {
    id: number;
    status: string;
    title: string;
};

const emberColor = (status: string) =>
    status === 'succeeded' ? '#f97316' : status === 'failed' ? '#ef4444' : '#57534e';

export function CoalBed({ embers }: { embers: Ember[] }) {
    if (embers.length === 0) {
        return (
            <div className="rounded-lg border border-kiln-border bg-kiln-surface px-4 py-3 font-mono text-xs text-kiln-muted">
                a cold kiln — no firings yet
            </div>
        );
    }

    return (
        <div className="flex items-end gap-1.5 overflow-x-auto rounded-lg border border-kiln-border bg-kiln-surface px-3 py-2">
            {embers.map((ember, index) => {
                const age = embers.length - index;
                const glow = Math.max(0.25, 1 - age * 0.09);
                const size = 6 + glow * 8;

                return (
                    <a
                        key={ember.id}
                        href={`/builds/${ember.id}`}
                        title={`firing #${ember.id} — ${ember.status}`}
                        className="group relative flex flex-col items-center justify-end"
                        style={{ minWidth: size + 10 }}
                    >
                        <span
                            className="rounded-full transition-all group-hover:scale-125"
                            style={{
                                width: size,
                                height: size,
                                background: emberColor(ember.status),
                                opacity: glow,
                                boxShadow: `0 0 ${size}px ${emberColor(ember.status)}${status === 'succeeded' ? '' : '66'}`,
                            }}
                        />
                        <span className="mt-1 font-mono text-[10px] text-kiln-muted opacity-0 transition-opacity group-hover:opacity-100">
                            #{ember.id}
                        </span>
                    </a>
                );
            })}
        </div>
    );
}
