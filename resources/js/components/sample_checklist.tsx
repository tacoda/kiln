import { Link } from '@inertiajs/react';
import { useState } from 'react';

/// Dismissal persists only in the browser: no database field, no server
/// round-trip, so the checklist can never block or flake a page.
const STORAGE_KEY = 'kiln:sample-checklist';

type Props = {
    repositoryId: number;
    changeRequestId?: number | null;
};

function readDismissed(): boolean {
    try {
        return typeof window !== 'undefined' && window.localStorage.getItem(STORAGE_KEY) === '1';
    } catch {
        return false;
    }
}

/// The guided next steps after the sample run: open a change request, edit a
/// file and commit in the browser to fire the checks, land on passing
/// evidence. Pages mount it only for sample repositories; it is dismissible
/// and never blocks the page underneath.
export function SampleChecklist({ repositoryId, changeRequestId = null }: Props) {
    const [dismissed, setDismissed] = useState(readDismissed);

    if (dismissed) {
        return null;
    }

    const steps: { label: string; hint: string; href: string | null }[] = [
        {
            label: 'Open a change request',
            hint: 'kiln cuts the branch from the default branch',
            href: `/repositories/${repositoryId}/change-requests`,
        },
        {
            label: 'Edit a file and commit in the browser',
            hint: 'the commit fires the checks',
            href: changeRequestId ? `/change-requests/${changeRequestId}/files` : null,
        },
        {
            label: 'Land when the evidence passes',
            hint: 'the change branch must run green',
            href: changeRequestId ? `/change-requests/${changeRequestId}` : null,
        },
    ];

    return (
        <aside
            aria-label="guided next steps"
            className="rounded-lg border border-kiln-border-bright bg-kiln-surface/60 px-5 py-4"
        >
            <div className="flex items-center justify-between gap-3">
                <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                    next steps — the change request loop
                </h2>
                <button
                    type="button"
                    onClick={() => {
                        try {
                            window.localStorage.setItem(STORAGE_KEY, '1');
                        } catch {
                            // storage unavailable (private mode): dismiss for this page only
                        }
                        setDismissed(true);
                    }}
                    className="font-mono text-[10px] text-kiln-muted hover:text-ember-bright"
                >
                    dismiss
                </button>
            </div>
            <ol className="mt-3 space-y-2">
                {steps.map((step, index) => (
                    <li key={step.label} className="flex items-baseline gap-3 text-sm">
                        <span className="font-mono text-xs text-ember-bright">{index + 1}</span>
                        {step.href ? (
                            <Link href={step.href} className="text-kiln-text hover:text-ember-bright hover:underline">
                                {step.label}
                            </Link>
                        ) : (
                            <span className="text-kiln-dim">{step.label}</span>
                        )}
                        <span className="font-mono text-[10px] text-kiln-muted">{step.hint}</span>
                    </li>
                ))}
            </ol>
        </aside>
    );
}
