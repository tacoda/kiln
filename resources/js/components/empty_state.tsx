import type { ReactNode } from 'react';

import { KilnMark } from './kiln_mark';

/// An empty state carries the kiln art and a one-line pointer to the next
/// action.
export function EmptyState({ hint, children }: { hint: string; children?: ReactNode }) {
    return (
        <div className="flex flex-col items-center rounded-lg border border-dashed border-kiln-border-bright px-6 py-10 text-center">
            <KilnMark className="h-8 w-8 text-kiln-border-bright" aria-hidden="true" />
            <p className="mt-3 text-sm text-kiln-muted">{hint}</p>
            {children && <div className="mt-4">{children}</div>}
        </div>
    );
}
