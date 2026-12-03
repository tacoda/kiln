import { Form, Link } from '@inertiajs/react';

import { KilnMark } from '../../components/kiln_mark';

export default function Register() {
    return (
        <main className="flex min-h-screen items-center justify-center bg-zinc-950 text-zinc-200">
            <div className="w-80 space-y-6">
                <div className="flex items-center justify-center gap-2">
                    <KilnMark className="h-9 w-9 text-amber-500" />
                    <h1 className="font-mono text-2xl tracking-tight text-amber-400">kiln</h1>
                </div>
                <p className="text-center text-sm text-zinc-400">Create your account.</p>

                <Form action="/register" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <input
                                name="name"
                                placeholder="Name"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm"
                            />
                            {errors.name && <p className="text-xs text-red-400">{errors.name}</p>}
                            <input
                                name="email"
                                type="email"
                                placeholder="Email"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm"
                            />
                            {errors.email && <p className="text-xs text-red-400">{errors.email}</p>}
                            <input
                                name="password"
                                type="password"
                                placeholder="Password (8+ characters)"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm"
                            />
                            {errors.password && <p className="text-xs text-red-400">{errors.password}</p>}
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                            >
                                Create account
                            </button>
                        </>
                    )}
                </Form>

                <p className="text-center text-xs text-zinc-500">
                    Already have an account?{' '}
                    <Link href="/login" className="text-amber-400 hover:underline">
                        Sign in
                    </Link>
                </p>
            </div>
        </main>
    );
}
