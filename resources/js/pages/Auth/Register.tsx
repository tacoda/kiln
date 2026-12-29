import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/button';
import { FormField } from '../../components/form_field';
import { KilnMark } from '../../components/kiln_mark';

export default function Register() {
    return (
        <main className="flex min-h-screen items-center justify-center bg-kiln-bg text-kiln-text">
            <div className="w-80 space-y-6">
                <div className="flex items-center justify-center gap-2">
                    <KilnMark className="h-9 w-9 text-ember" />
                    <h1 className="font-mono text-2xl tracking-tight text-ember-bright">kiln</h1>
                </div>
                <p className="text-center text-sm text-kiln-dim">Create your account.</p>

                <Form action="/register" method="post" className="space-y-3">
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
