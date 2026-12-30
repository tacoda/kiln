import type { ButtonHTMLAttributes, ReactNode } from 'react';

export type ButtonVariant = 'primary' | 'secondary' | 'danger' | 'ghost';

const VARIANTS: Record<ButtonVariant, string> = {
    primary: 'border-ember bg-ember text-kiln-bg hover:bg-ember-bright',
    secondary: 'border-kiln-border-bright bg-kiln-surface text-kiln-text hover:border-ember hover:text-ember-bright',
    danger: 'border-kiln-danger/60 bg-kiln-surface text-kiln-danger hover:bg-kiln-danger/10 hover:border-kiln-danger',
    ghost: 'border-transparent text-kiln-dim hover:bg-kiln-surface2 hover:text-kiln-text',
};

const BASE =
    'inline-flex items-center justify-center gap-2 rounded-md border px-4 py-2 font-mono text-sm ' +
    'transition-colors disabled:cursor-not-allowed disabled:opacity-50';

/// One button for the whole app. `processing` is a real state, not just a
/// spinner: the button announces it and stays disabled, and the label stays
/// readable, so the state never rides on colour or opacity alone.
export function Button({
    variant = 'primary',
    processing = false,
    disabled = false,
    type = 'button',
    className = '',
    children,
    ...rest
}: {
    variant?: ButtonVariant;
    processing?: boolean;
    children: ReactNode;
} & Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children'>) {
    return (
        <button
            type={type}
            disabled={disabled || processing}
            aria-disabled={disabled || processing || undefined}
            aria-busy={processing || undefined}
            className={`${BASE} ${VARIANTS[variant]} ${className}`}
            {...rest}
        >
            {children}
            {processing && (
                <span aria-hidden="true" className="animate-pulse">
                    …
                </span>
            )}
        </button>
    );
}
