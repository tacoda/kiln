/// One color language for statuses, on kiln tokens. The marker's shape
/// differs per state as well as its colour, so a status never rides on
/// colour alone.
const STYLES: Record<string, { box: string; marker: string }> = {
    succeeded: {
        box: 'border-kiln-success/40 bg-kiln-success/10 text-kiln-success',
        marker: 'rounded-full bg-kiln-success',
    },
    passed: {
        box: 'border-kiln-success/40 bg-kiln-success/10 text-kiln-success',
        marker: 'rounded-full bg-kiln-success',
    },
    merged: {
        box: 'border-kiln-success/40 bg-kiln-success/10 text-kiln-success',
        marker: 'rounded-full bg-kiln-success',
    },
    failed: { box: 'border-kiln-danger/40 bg-kiln-danger/10 text-kiln-danger', marker: 'rounded-sm bg-kiln-danger' },
    running: { box: 'border-ember/50 bg-ember/10 text-ember-bright', marker: 'animate-pulse rounded-full bg-ember' },
    open: { box: 'border-ember/50 bg-ember/10 text-ember-bright', marker: 'animate-pulse rounded-full bg-ember' },
    queued: {
        box: 'border-kiln-border-bright bg-kiln-surface2 text-kiln-dim',
        marker: 'rounded-full border border-kiln-muted',
    },
    pending: {
        box: 'border-kiln-border-bright bg-kiln-surface2 text-kiln-dim',
        marker: 'rounded-full border border-kiln-muted',
    },
    closed: {
        box: 'border-kiln-border-bright bg-kiln-surface2 text-kiln-dim',
        marker: 'rounded-sm border border-kiln-muted',
    },
    cancelled: {
        box: 'border-kiln-border-bright bg-kiln-surface2 text-kiln-dim',
        marker: 'rounded-sm border border-kiln-muted',
    },
};

const FALLBACK = {
    box: 'border-kiln-border-bright bg-kiln-surface2 text-kiln-dim',
    marker: 'rounded-full border border-kiln-muted',
};

export function StatusBadge({ status }: { status: string }) {
    const style = STYLES[status] ?? FALLBACK;

    return (
        <span className={`inline-flex items-center gap-1.5 rounded border px-2 py-0.5 font-mono text-xs ${style.box}`}>
            <span aria-hidden="true" className={`inline-block h-1.5 w-1.5 ${style.marker}`} />
            {status}
        </span>
    );
}
