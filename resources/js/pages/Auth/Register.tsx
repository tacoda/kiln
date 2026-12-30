import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/button';
import { FormField } from '../../components/form_field';
import { KilnMark } from '../../components/kiln_mark';

type Props = {
    registration_mode: string;
    registration_refusal: string | null;
    invite: string | null;
};

export default function Register({ registration_refusal, invite }: Props) {
    // A flashed invite link lands here as ?invite=...; the form carries the
    // same token so the registration consumes it.
    const action = invite ? `/register?invite=${encodeURIComponent(invite)}` : '/register';

    return (
        <main className="flex min-h-screen items-center justify-center bg-kiln-bg text-kiln-text">
            <div className="w-80 max-w-full space-y-6 px-4 sm:px-0">
                <div className="flex items-center justify-center gap-2">
                    <KilnMark className="h-9 w-9 text-ember" />
                    <h1 className="font-mono text-2xl tracking-tight text-ember-bright">kiln</h1>
                </div>
                {registration_refusal ? (
                    <p className="rounded-md border border-kiln-danger/60 bg-kiln-surface px-3 py-2 text-center text-sm text-kiln-danger">
                        {registration_refusal}
                    </p>
                ) : (
                    <>
                        <p className="text-center text-sm text-kiln-dim">Create your account.</p>

                        <Form action={action} method="post" className="space-y-3">
                            {({ errors, processing }) => (
                                <>
                                    <FormField
                                        name="name"
                                        label="Name"
                                        placeholder="Name"
                                        autoComplete="name"
                                        error={errors.name}
                                    />
                                    <FormField
                                        name="email"
                                        type="email"
                                        label="Email"
                                        placeholder="you@example.com"
                                        autoComplete="email"
                                        error={errors.email}
                                    />
                                    <FormField
                                        name="password"
                                        type="password"
                                        label="Password"
                                        hint="8+ characters"
                                        placeholder="Password (8+ characters)"
                                        autoComplete="new-password"
                                        error={errors.password}
                                    />
                                    <Button type="submit" processing={processing} className="w-full">
                                        Create account
                                    </Button>
                                </>
                            )}
                        </Form>
                    </>
                )}

                <p className="text-center text-xs text-kiln-muted">
                    Already have an account?{' '}
                    <Link href="/login" className="text-ember-bright hover:underline">
                        Sign in
                    </Link>
                </p>
            </div>
        </main>
    );
}
