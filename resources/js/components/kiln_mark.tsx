/// The kiln mark: a brick dome with a dark firebox and a glowing ember inside.
export function KilnMark({ className = 'h-6 w-6' }: { className?: string }) {
    return (
        <svg viewBox="0 0 24 24" fill="none" className={className} aria-hidden="true">
            <defs>
                <linearGradient id="kiln-ember" x1="12" y1="15" x2="12" y2="20" gradientUnits="userSpaceOnUse">
                    <stop offset="0" stopColor="#fbbf24" />
                    <stop offset="1" stopColor="#f97316" />
                </linearGradient>
            </defs>
            <path
                d="M4 21v-8c0-4.4 3.6-8 8-8s8 3.6 8 8v8"
                stroke="currentColor"
                strokeWidth="1.6"
                strokeLinecap="round"
            />
            <path d="M2.5 21h19" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
            <path d="M9 21v-3.4a3 3 0 0 1 6 0V21z" fill="#3d2712" />
            <path d="M9 21v-3.4a3 3 0 0 1 6 0V21" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
            <path d="M10.4 21v-2.2a1.6 1.6 0 0 1 3.2 0V21z" fill="#0a0a0a" />
            <path
                d="M12 19.6c-1 0-1.8-.8-1.8-1.8 0-1.1 1.1-1.9 1.8-3 .7 1.1 1.8 1.9 1.8 3 0 1-.8 1.8-1.8 1.8z"
                fill="url(#kiln-ember)"
            />
        </svg>
    );
}
