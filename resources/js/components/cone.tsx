// Pyrometric cones — the real pottery instrument — as check indicators.
// A cone stands while its firing runs, bends when it passes, and slumps
// when it fails. Bent cones are how potters know a kiln reached heat.
export type ConeState = 'pending' | 'running' | 'succeeded' | 'failed';

export function Cone({
    state,
    className = 'h-5 w-5',
    label,
}: {
    state: ConeState;
    className?: string;
    label?: string;
}) {
    // Geometry: a tall thin triangle standing on a small base.
    const standing = 'M8 2 L11.5 15 L4.5 15 Z';
    const bent = 'M8 2 C9 9 10.5 12.5 13.5 14.5 L12 15.5 L4.5 15 L7.8 6 Z';
    const slumped = 'M8 2 C7 8 5 11 3 13.5 L4.5 15 L11 15 L9.5 9 Z';

    const colors: Record<ConeState, { fill: string; tip: string }> = {
        pending: { fill: '#57534e', tip: '#78716c' },
        running: { fill: '#c2410c', tip: '#fb923c' },
        succeeded: { fill: '#b45309', tip: '#fbbf24' },
        failed: { fill: '#7f1d1d', tip: '#f87171' },
    };

    const safe: ConeState = state === 'running' || state === 'succeeded' || state === 'failed' ? state : 'pending';

    const path = safe === 'succeeded' ? bent : safe === 'failed' ? slumped : standing;

    const tilt = safe === 'pending' ? '' : safe === 'running' ? 'animate-pulse' : '';

    return (
        <svg viewBox="0 0 16 17" className={className} role="img" aria-label={label ?? `check ${safe}`}>
            <title>{label ?? `check ${safe}`}</title>
            {/* base */}
            <path d="M3 16.4 H13" stroke={colors[safe].fill} strokeWidth="1.2" strokeLinecap="round" />
            <path
                d={path}
                fill={colors[safe].fill}
                stroke={colors[safe].tip}
                strokeWidth={safe === 'running' ? 0.9 : 0}
                className={tilt}
            />
            {safe === 'succeeded' && (
                // the bent tip glows: the cone reached heat
                <circle cx={13.1} cy={14.3} r={1.1} fill="#fbbf24" />
            )}
            {safe === 'failed' && <path d="M4 13.4 L7 11.2" stroke="#f87171" strokeWidth="1" strokeLinecap="round" />}
        </svg>
    );
}
