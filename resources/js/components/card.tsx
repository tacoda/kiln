import type { ReactNode } from 'react';

/// The one card surface: clay hairline, warm surface, optional header with a
/// title and actions.
export function Card({
    title,
    actions,
    className = '',
    children,
}: {
    title?: ReactNode;
    actions?: ReactNode;
    className?: string;
    children?: ReactNode;
}) {
    return (
        <section className={`rounded-lg border border-kiln-border bg-kiln-surface p-5 ${className}`}>
            {(title || actions) && (
                <header className="mb-3 flex items-center justify-between gap-3">
                    {title && <h2 className="text-sm font-medium text-kiln-text">{title}</h2>}
                    {actions && <div className="flex items-center gap-2">{actions}</div>}
                </header>
            )}
            {children}
        </section>
    );
}

/// A panel is a card with roomier padding, for pages that need it.
export function Panel({ className = '', ...rest }: Parameters<typeof Card>[0]) {
    return <Card className={`p-6 ${className}`} {...rest} />;
}
