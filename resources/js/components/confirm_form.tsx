import type { FormComponentRef, FormComponentSlotProps } from '@inertiajs/core';
import { Form } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useRef, useState } from 'react';

import { Button } from './button';
import type { ButtonVariant } from './button';
import { ConfirmDialog } from './confirm_dialog';

export type ConfirmFormSlot<TForm extends object = Record<string, any>> = FormComponentSlotProps<TForm>;

/// A destructive form that asks first: the button opens the shared
/// ConfirmDialog, and confirming submits the wrapped form. The dialog text
/// names the exact consequence and whether it can be undone.
export function ConfirmForm<TForm extends object = Record<string, any>>({
    action,
    method = 'post',
    title,
    body,
    confirmLabel,
    cancelLabel = 'Cancel',
    danger = true,
    label,
    variant,
    disabled = false,
    buttonClassName,
    className,
    children,
}: {
    action: string;
    method?: 'get' | 'post' | 'put' | 'patch' | 'delete';
    title: string;
    body: string;
    confirmLabel: string;
    cancelLabel?: string;
    danger?: boolean;
    label: ReactNode;
    variant?: ButtonVariant;
    disabled?: boolean;
    buttonClassName?: string;
    className?: string;
    children?: ReactNode | ((slot: ConfirmFormSlot<TForm>) => ReactNode);
}) {
    const [open, setOpen] = useState(false);
    const form = useRef<FormComponentRef<TForm>>(null);

    return (
        <>
            <Form<TForm> ref={form} action={action} method={method} className={className}>
                {(slot) => (
                    <>
                        {typeof children === 'function' ? children(slot) : children}
                        <Button
                            type="button"
                            variant={variant}
                            processing={slot.processing}
                            disabled={disabled}
                            className={buttonClassName}
                            onClick={() => setOpen(true)}
                        >
                            {label}
                        </Button>
                    </>
                )}
            </Form>
            <ConfirmDialog
                open={open}
                title={title}
                body={body}
                confirmLabel={confirmLabel}
                cancelLabel={cancelLabel}
                danger={danger}
                onConfirm={() => {
                    setOpen(false);
                    form.current?.submit();
                }}
                onCancel={() => setOpen(false)}
            />
        </>
    );
}
