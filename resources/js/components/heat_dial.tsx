// The heat dial: a running firing shown as a kiln temperature gauge that
// climbs as steps pass. Landed firings settle; failed ones crack the glass.

export function HeatDial({
    passed,
    total,
    status,
    className = 'h-16 w-16',
    label,
}: {
    passed: number;
    total: number;
    status: 'running' | 'succeeded' | 'failed' | 'pending';
    className?: string;
    label?: string;
}) {
    const anglePerStep = 270 / Math.max(total, 1);

    // The needle starts at 225deg (bottom-left) and sweeps 270deg clockwise.
    const needleAngle = 225 + anglePerStep * passed;

    const radius = 26;
    const cx = 32;
    const cy = 32;

    const arc = (from: number, to: number) => {
        const point = (deg: number) => {
            const rad = ((deg - 90) * Math.PI) / 180;
            return [cx + radius * Math.cos(rad), cy + radius * Math.sin(rad)];
        };
        const [x1, y1] = point(from);
        const [x2, y2] = point(to);
        const large = to - from > 180 ? 1 : 0;
        return `M ${x1} ${y1} A ${radius} ${radius} 0 ${large} 1 ${x2} ${y2}`;
    };

    const heat = passed / Math.max(total, 1);
    const heatColor =
        status === 'failed' ? '#f87171' : status === 'succeeded' ? '#fbbf24' : heat > 0.6 ? '#f97316' : '#c2410c';

    const needleEnd = (() => {
        const rad = ((needleAngle - 90) * Math.PI) / 180;
        return [cx + (radius - 8) * Math.cos(rad), cy + (radius - 8) * Math.sin(rad)];
    })();

    return (
        <svg viewBox="0 0 64 64" className={className} role="img" aria-label={label ?? `${passed}/${total} steps`}>
            <title>{label ?? `${passed}/${total} steps`}</title>
            {/* the full sweep, in clay */}
            <path d={arc(225, 495)} stroke="#3e2f21" strokeWidth="5" fill="none" strokeLinecap="round" />
            {/* the heated sweep */}
            {passed > 0 && (
                <path
                    d={arc(225, needleAngle)}
                    stroke={heatColor}
                    strokeWidth="5"
                    fill="none"
                    strokeLinecap="round"
                    opacity={status === 'failed' ? 0.6 : 1}
                />
            )}
            {/* ticks */}
            {[0, 1, 2, 3].map((tick) => {
                const deg = 225 + tick * (270 / 3);
                const rad = ((deg - 90) * Math.PI) / 180;
                return (
                    <line
                        key={tick}
                        x1={cx + (radius + 4) * Math.cos(rad)}
                        y1={cy + (radius + 4) * Math.sin(rad)}
                        x2={cx + (radius + 7) * Math.cos(rad)}
                        y2={cy + (radius + 7) * Math.sin(rad)}
                        stroke="#57534e"
                        strokeWidth="1"
                    />
                );
            })}
            {/* the needle */}
            <line
                x1={cx}
                y1={cy}
                x2={needleEnd[0]}
                y2={needleEnd[1]}
                stroke={status === 'running' ? '#fb923c' : '#a8a29e'}
                strokeWidth="2"
                strokeLinecap="round"
            />
            <circle cx={cx} cy={cy} r={2.4} fill="#e7e5e4" />
            {status === 'failed' && <path d="M26 22 L38 30" stroke="#f87171" strokeWidth="1.6" />}
        </svg>
    );
}
