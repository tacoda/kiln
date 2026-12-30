import { Form, Link } from '@inertiajs/react';
import { useRef } from 'react';
import type { ReactNode } from 'react';

import { useFocusTrap } from '../lib/focus';
import { Button } from './button';
import { KilnMark } from './kiln_mark';

export type NavItem = { href: string; label: string; active?: boolean };

/// The below-md navigation drawer: a modal dialog hosting the same nav, the
/// unread badge slot, and the user block. Focus rules (trap, Escape, focus
/// return) come entirely from useFocusTrap.
export function MobileDrawer({
    open,
    onClose,
    items,
    user,
    badge,
}: {
    open: boolean;
    onClose: () => void;
    items: NavItem[];
    user: { name: string; email: string } | null;
    badge?: ReactNode;
}) {
    const containerRef = useRef<HTMLDivElement>(null);

    useFocusTrap({ active: open, onClose, containerRef });

    if (!open) {
        return null;
    }

    return (
        <div
            className="fixed inset-0 z-50 bg-black/70 md:hidden"
            onClick={onClose}
        >
            <div
                ref={containerRef}
                id="mobile-drawer"
                role="dialog"
                aria-modal="true"
                aria-label="navigation"
                className="absolute inset-y-0 left-0 flex w-56 max-w-[85vw] flex-col border-r border-kiln-border bg-kiln-surface px-4 py-6"
                onClick={(event) => event.stopPropagation()}
            >
                <div className="flex items-center justify-between">
                    <span className="flex items-center gap-2 font-mono text-lg text-ember-bright">
                        <KilnMark className="h-6 w-6 text-ember" />
                        kiln
                    </span>
                    <Button variant="ghost" aria-label="close" className="px-2 py-1" onClick={onClose}>
                        <svg viewBox="0 0 24 24" fill="none" className="h-5 w-5" aria-hidden="true">
                            <path
                                d="M6 6l12 12M18 6L6 18"
                                stroke="currentColor"
                                strokeWidth="1.6"
                                strokeLinecap="round"
                            />
                        </svg>
                    </Button>
                </div>

                <nav aria-label="main" className="mt-10 space-y-1 font-mono text-sm">
                    {items.map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            onClick={onClose}
                            aria-current={item.active ? 'page' : undefined}
                            className="flex items-center gap-2 rounded-md px-3 py-2 text-kiln-dim hover:bg-kiln-surface2 hover:text-ember-bright aria-[current='page']:bg-kiln-surface2 aria-[current='page']:text-ember-bright"
                        >
                            {item.label}
                            {item.href === '/notifications' ? badge : null}
                        </Link>
                    ))}
                </nav>

                <p className="mt-4 px-3 font-mono text-[10px] text-kiln-muted">
                    <kbd className="rounded border border-kiln-border-bright px-1">⌘K</kbd> to navigate anywhere
                </p>

                <div className="mt-auto border-t border-kiln-border pt-4">
                    {user && (
                        <>
                            <p className="px-3 font-mono text-xs text-kiln-dim">{user.name}</p>
                            <p className="px-3 font-mono text-xs text-kiln-muted">{user.email}</p>
                            <Form action="/logout" method="post" className="mt-2">
                                <Button
                                    type="submit"
                                    variant="ghost"
                                    className="w-full justify-start px-3 py-1.5 text-xs"
                                >
                                    sign out
                                </Button>
                            </Form>
                        </>
                    )}
                </div>
            </div>
        </div>
    );
}
