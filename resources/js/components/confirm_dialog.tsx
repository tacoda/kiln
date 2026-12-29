import { useEffect, useId, useRef } from 'react';

import { Button } from './button';

const FOCUSABLE =
    'a[href], button:not([disabled]), input:not([disabled]), textarea:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])';

/// A modal confirmation: focus moves into the dialog on open, Tab and
/// Shift+Tab stay trapped inside, Escape cancels, and focus returns to the
/// control that opened it.
export function ConfirmDialog({
    open,
    title,
    body,
    confirmLabel = 'Confirm',
    cancelLabel = 'Cancel',
    danger = false,
    onConfirm,
    onCancel,
}: {
    open: boolean;
    title: string;
    body?: string;
    confirmLabel?: string;
    cancelLabel?: string;
    danger?: boolean;
    onConfirm: () => void;
    onCancel: () => void;
}) {
    const dialogRef = useRef<HTMLDivElement>(null);
    const returnFocusTo = useRef<HTMLElement | null>(null);
    const titleId = useId();
    const bodyId = useId();

    useEffect(() => {
        if (!open) return;

        returnFocusTo.current = document.activeElement as HTMLElement | null;

        const dialog = dialogRef.current;
        const focusables = dialog?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [];
        (focusables[0] ?? dialog)?.focus();

        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                event.stopPropagation();
                onCancel();
                return;
            }

            if (event.key !== 'Tab' || !dialog) return;

            const items = Array.from(dialog.querySelectorAll<HTMLElement>(FOCUSABLE));
            if (items.length === 0) return;

            const first = items[0];
            const last = items[items.length - 1];
            const active = document.activeElement as HTMLElement | null;

            if (event.shiftKey && (active === first || !dialog.contains(active))) {
                event.preventDefault();
                last.focus();
            } else if (!event.shiftKey && (active === last || !dialog.contains(active))) {
                event.preventDefault();
                first.focus();
            }
        };

        document.addEventListener('keydown', onKeyDown, true);

        return () => {
            document.removeEventListener('keydown', onKeyDown, true);
            returnFocusTo.current?.focus();
        };
    }, [open, onCancel]);

    if (!open) return null;

    return (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-kiln-bg/80 px-4" onClick={onCancel}>
            <div
                ref={dialogRef}
                role="alertdialog"
                aria-modal="true"
                aria-labelledby={titleId}
                aria-describedby={body ? bodyId : undefined}
                tabIndex={-1}
                onClick={(event) => event.stopPropagation()}
                className="w-full max-w-md rounded-lg border border-kiln-border-bright bg-kiln-surface p-6 shadow-lg"
            >
                <h2 id={titleId} className="font-mono text-base text-kiln-text">
                    {title}
                </h2>
                {body && (
                    <p id={bodyId} className="mt-2 text-sm text-kiln-dim">
                        {body}
                    </p>
                )}
                <div className="mt-6 flex justify-end gap-2">
                    <Button variant="secondary" onClick={onCancel}>
                        {cancelLabel}
                    </Button>
                    <Button variant={danger ? 'danger' : 'primary'} onClick={onConfirm}>
                        {confirmLabel}
                    </Button>
                </div>
            </div>
        </div>
    );
}
