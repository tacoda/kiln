/// One color language for statuses: amber running, green passed, red
/// failed, gray pending.
const COLORS: Record<string, string> = {
    succeeded: 'border-emerald-800 bg-emerald-950/50 text-emerald-400',
    passed: 'border-emerald-800 bg-emerald-950/50 text-emerald-400',
    failed: 'border-red-900 bg-red-950/50 text-red-400',
    running: 'border-amber-800 bg-amber-950/50 text-amber-300',
    queued: 'border-zinc-700 bg-zinc-900 text-zinc-400',
    pending: 'border-zinc-700 bg-zinc-900 text-zinc-400',
    open: 'border-amber-800 bg-amber-950/50 text-amber-300',
    closed: 'border-zinc-700 bg-zinc-900 text-zinc-400',
    merged: 'border-emerald-800 bg-emerald-950/50 text-emerald-400',
    cancelled: 'border-zinc-700 bg-zinc-900 text-zinc-400',
};

export function StatusBadge({ status }: { status: string }) {
    const color = COLORS[status] ?? 'border-zinc-700 bg-zinc-900 text-zinc-400';

    return <span className={`rounded border px-2 py-0.5 font-mono text-xs ${color}`}>{status}</span>;
}
