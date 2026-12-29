import type { ReactNode } from 'react';

export type AlertTone = 'info' | 'success' | 'warning' | 'danger';

const TONES: Record<AlertTone, { box: string; text: string; marker: string }> = {
    info: { box: 'border-kiln-border-bright bg-kiln-surface2', text: 'text-kiln-text', marker: 'bg-ember' },
    success: { box: 'border-kiln-success/40 bg-kiln-success/10', text: 'text-kiln-success', marker: 'bg-kiln-success' },
    warning: { box: 'border-kiln-warning/40 bg-kiln-warning/10', text: 'text-kiln-warning', marker: 'bg-kiln-warning' },
    danger: { box: 'border-kiln-danger/40 bg-kiln-danger/10', text: 'text-kiln-danger', marker: 'bg-kiln-danger' },
};

/// A one-line announcement. The marker's shape differs per tone as well as
/// its colour, and the tone word is always part of the visible text.
export function Alert({
    tone = 'info',
    title,
    children,
    className = '',
}: {
    tone?: AlertTone;
    title?: string;
    children?: ReactNode;
    className?: string;
}) {
    const styles = TONES[tone];

    return (
        <div
            role={tone === 'danger' ? 'alert' : 'status'}
            className={`flex items-start gap-3 rounded-lg border px-4 py-3 text-sm ${styles.box} ${className}`}
        >
            <span
                aria-hidden="true"
                className={`mt-1.5 h-2 w-2 shrink-0 ${styles.marker} ${tone === 'danger' ? 'rounded-sm' : 'rounded-full'}`}
            />
            <div>
                {title && <p className={`font-mono text-xs uppercase tracking-wider ${styles.text}`}>{title}</p>}
                {children && <div className="mt-0.5 text-kiln-text">{children}</div>}
            </div>
        </div>
    );
}
