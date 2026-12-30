import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/button';
import { FormField } from '../../components/form_field';
import { KilnMark } from '../../components/kiln_mark';

type Props = {
    login_refusal: string | null;
};

export default function Login({ login_refusal }: Props) {
    return (
        <main className="flex min-h-screen items-center justify-center bg-kiln-bg text-kiln-text">
            <div className="w-80 max-w-full space-y-6 px-4 sm:px-0">
                <div className="flex items-center justify-center gap-2">
                    <KilnMark className="h-9 w-9 text-ember" />
                    <h1 className="font-mono text-2xl tracking-tight text-ember-bright">kiln</h1>
                </div>
                <p className="text-center text-sm text-kiln-dim">
                    A free, self-hosted git forge that runs your builds and agents.
                </p>

                {login_refusal && (
                    <p className="rounded-md border border-red-900/60 bg-red-950/40 px-3 py-2 text-center text-sm text-red-300">
                        {login_refusal}
                    </p>
                )}

                <Form action="/login" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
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
                                placeholder="Password"
                                autoComplete="current-password"
                                error={errors.password}
                            />
                            <Button type="submit" processing={processing} className="w-full">
                                Sign in
                            </Button>
                        </>
                    )}
                </Form>

                <p className="text-center text-xs text-kiln-muted">
                    No account?{' '}
                    <Link href="/register" className="text-ember-bright hover:underline">
                        Create one
                    </Link>
                </p>
            </div>
        </main>
    );
}
