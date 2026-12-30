import { usePage } from '@inertiajs/react';
import { useId } from 'react';
import type { InputHTMLAttributes, ReactNode, SelectHTMLAttributes, TextareaHTMLAttributes } from 'react';

type FieldKind = 'input' | 'textarea' | 'select';

const CONTROL =
    'w-full rounded-md border border-kiln-border-bright bg-kiln-surface px-3 py-2 text-sm text-kiln-text ' +
    'placeholder:text-kiln-muted aria-invalid:border-kiln-danger';

type Common = {
    label: string;
    hint?: string;
    error?: string;
    className?: string;
    children?: ReactNode;
};

/// One form field for the whole app: a persistent label (a placeholder is an
/// example, never a label), an optional hint and an error, both wired to the
/// control with aria-describedby; an invalid control gets aria-invalid.
export function FormField({
    as = 'input',
    id,
    label,
    hint,
    error,
    className = '',
    name,
    defaultValue,
    children,
    ...rest
}: Common & { as?: FieldKind; id?: string } & Partial<
        InputHTMLAttributes<HTMLInputElement> &
            TextareaHTMLAttributes<HTMLTextAreaElement> &
            SelectHTMLAttributes<HTMLSelectElement>
    >) {
    const autoId = useId();
    const fieldId = id ?? `field-${autoId}`;
    const hintId = `${fieldId}-hint`;
    const errorId = `${fieldId}-error`;
    const describedBy = [hint ? hintId : null, error ? errorId : null].filter(Boolean).join(' ') || undefined;

    // A submission that was sent back (a refusal or a validation error)
    // flashes its input; restore it when no explicit default was given.
    const { old } = usePage<{ old?: Record<string, unknown> | null }>().props;
    const flashed = name != null && old && typeof old[name] === 'string' ? (old[name] as string) : undefined;

    const aria = {
        id: fieldId,
        'aria-invalid': error ? true : undefined,
        'aria-describedby': describedBy,
        className: CONTROL,
    };

    const control = { name, defaultValue: defaultValue ?? flashed };

    return (
        <div className={className}>
            <label htmlFor={fieldId} className="mb-1 block font-mono text-xs uppercase tracking-wider text-kiln-muted">
                {label}
            </label>
            {as === 'textarea' ? (
                <textarea {...aria} {...control} {...(rest as TextareaHTMLAttributes<HTMLTextAreaElement>)}>
                    {children}
                </textarea>
            ) : as === 'select' ? (
                <select {...aria} {...control} {...(rest as SelectHTMLAttributes<HTMLSelectElement>)}>
                    {children}
                </select>
            ) : (
                <input {...aria} {...control} {...(rest as InputHTMLAttributes<HTMLInputElement>)} />
            )}
            {hint && (
                <p id={hintId} className="mt-1 text-xs text-kiln-muted">
                    {hint}
                </p>
            )}
            {error && (
                <p id={errorId} role="alert" className="mt-1 text-xs text-kiln-danger">
                    {error}
                </p>
            )}
        </div>
    );
}
