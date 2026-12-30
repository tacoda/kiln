import { useEffect, useRef } from 'react';
import type { RefObject } from 'react';

// Elements the trap cycles through, in DOM order. Mirrors the selector the
// e2e oracle counts, so the wrap boundaries always match the visible set.
const FOCUSABLE_SELECTOR =
    'a[href], button, input, select, textarea, [tabindex]:not([tabindex="-1"])';

function focusableWithin(container: HTMLElement): HTMLElement[] {
    return Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter(
        (element) => !element.hasAttribute('disabled') && element.getClientRects().length > 0,
    );
}

/// The single owner of overlay focus rules (drawer, command palette): while an
/// overlay is open, Tab and Shift-Tab cycle focus inside it, Escape closes it,
/// and closing returns focus to the element that was focused before it opened
/// (falling back to the main landmark when that element is gone).
export function useFocusTrap<T extends HTMLElement>({
    active,
    onClose,
    containerRef,
}: {
    active: boolean;
    onClose: () => void;
    containerRef: RefObject<T | null>;
}) {
    const openerRef = useRef<Element | null>(null);

    // Open: remember the opener and move focus inside the overlay. Close:
    // hand focus back to the opener, or to the main landmark if the opener was
    // unmounted by the navigation that closed the overlay.
    useEffect(() => {
        if (!active) {
            return;
        }

        const container = containerRef.current;
        openerRef.current = document.activeElement;

        if (container) {
            const target = focusableWithin(container)[0] ?? container;
            target.focus();
        }

        return () => {
            const opener = openerRef.current;
            openerRef.current = null;

            if (opener && document.contains(opener)) {
                (opener as HTMLElement).focus();
            } else {
                document.getElementById('main-content')?.focus();
            }
        };
    }, [active, containerRef]);

    // While open, keep Tab cycling inside the overlay and close on Escape.
    useEffect(() => {
        if (!active) {
            return;
        }

        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                event.preventDefault();
                onClose();
                return;
            }

            if (event.key !== 'Tab') {
                return;
            }

            const container = containerRef.current;
            if (!container) {
                return;
            }

            const focusable = focusableWithin(container);
            if (focusable.length === 0) {
                event.preventDefault();
                return;
            }

            const first = focusable[0];
            const last = focusable[focusable.length - 1];
            const current = document.activeElement;
            const inside = !!current && container.contains(current);

            if (event.shiftKey) {
                if (!inside || current === first) {
                    event.preventDefault();
                    last.focus();
                }
            } else if (!inside || current === last) {
                event.preventDefault();
                first.focus();
            }
        };

        document.addEventListener('keydown', onKeyDown);
        return () => document.removeEventListener('keydown', onKeyDown);
    }, [active, onClose, containerRef]);
}
