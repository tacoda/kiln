import type { ReactNode } from 'react';

/// The one shared horizontal-scroll box for code, diff and editor blocks:
/// wide content scrolls inside this container and never leaks into the
/// page's own horizontal scroll. Always pair it with min-w-0 on the
/// surrounding flex/grid children so the box itself can shrink to the
/// viewport.
export function ScrollX({ className = '', children }: { className?: string; children?: ReactNode }) {
    return <div className={`max-w-full min-w-0 overflow-x-auto ${className}`}>{children}</div>;
}
