/// The kiln mark: a brick dome with a dark firebox and a glowing ember inside.
export function KilnMark({ className = 'h-6 w-6' }: { className?: string }) {
    return (
        <svg viewBox="0 0 24 24" fill="none" className={className} aria-hidden="true">
            <defs>
                <linearGradient id="kiln-ember" x1="12" y1="16" x2="12" y2="20" gradientUnits="userSpaceOnUse">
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
            <path d="M8 21v-4.2a4 4 0 0 1 8 0V21z" fill="#4b2e15" />
            <path d="M8 21v-4.2a4 4 0 0 1 8 0V21" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
            <ellipse cx="12" cy="18.4" rx="1.9" ry="2.5" fill="#0a0a0a" />
            <path
                d="M12 19.95c-.75 0-1.35-.6-1.35-1.35 0-.83.83-1.43 1.35-2.25.52.82 1.35 1.42 1.35 2.25 0 .75-.6 1.35-1.35 1.35z"
                fill="url(#kiln-ember)"
            />
        </svg>
    );
}
