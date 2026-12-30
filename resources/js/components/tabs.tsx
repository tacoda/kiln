import { Link } from '@inertiajs/react';
import { useRef } from 'react';
import type { KeyboardEvent } from 'react';

export type Tab = { label: string; href: string; active?: boolean };

/// URL-backed tabs: each tab is a real link, the address bar carries the
/// current one, and ArrowLeft/ArrowRight/Home/End move between them.
export function Tabs({ tabs, className = '' }: { tabs: Tab[]; className?: string }) {
    const listRef = useRef<HTMLDivElement>(null);

    const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
        const links = Array.from(listRef.current?.querySelectorAll<HTMLAnchorElement>('a[role="tab"]') ?? []);
        if (links.length === 0) return;

        const current = links.indexOf(document.activeElement as HTMLAnchorElement);
        let next = -1;

        if (event.key === 'ArrowRight') next = (current + 1) % links.length;
        else if (event.key === 'ArrowLeft') next = (current - 1 + links.length) % links.length;
        else if (event.key === 'Home') next = 0;
        else if (event.key === 'End') next = links.length - 1;

        if (next >= 0) {
            event.preventDefault();
            links[next].focus();
        }
    };

    return (
        <div
            ref={listRef}
            role="tablist"
            aria-label="sections"
            onKeyDown={onKeyDown}
            className={`flex gap-1 border-b border-kiln-border font-mono text-sm ${className}`}
        >
            {tabs.map((tab) => (
                <Link
                    key={tab.href}
                    href={tab.href}
                    role="tab"
                    aria-selected={tab.active || undefined}
                    aria-current={tab.active ? 'page' : undefined}
                    className={`-mb-px border-b-2 px-3 py-2 ${
                        tab.active
                            ? 'border-ember text-ember-bright'
                            : 'border-transparent text-kiln-muted hover:border-kiln-border-bright hover:text-kiln-text'
                    }`}
                >
                    {tab.label}
                </Link>
            ))}
        </div>
    );
}
