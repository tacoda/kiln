import { Form, Link } from '@inertiajs/react';

import { KilnMark } from '../components/kiln_mark';

type Repository = {
    id: number;
    name: string;
    description: string | null;
};

export default function Dashboard({ repositories }: { repositories: Repository[] }) {
    return (
        <main className="mx-auto min-h-screen max-w-3xl bg-zinc-950 px-6 py-10 text-zinc-200">
            <header className="mb-8 flex items-center justify-between">
                <h1 className="flex items-center gap-2 font-mono text-xl text-amber-400">
                    <KilnMark className="h-6 w-6 text-amber-500" />
                    kiln
                </h1>
                <Form action="/logout" method="post">
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            className="font-mono text-xs text-zinc-500 hover:text-zinc-300"
                        >
                            sign out
                        </button>
                    )}
                </Form>
            </header>

            <section className="mb-10 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-4 text-sm font-medium text-zinc-300">New repository</h2>
                <Form action="/repositories" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <div className="flex gap-3">
                                <input
                                    name="name"
                                    placeholder="repository-name"
                                    className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                />
                                <input
                                    name="description"
                                    placeholder="Description (optional)"
                                    className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm"
                                />
                            </div>
                            <textarea
                                name="commands"
                                rows={3}
                                placeholder={'One build command per line, e.g.\nmake build\nmake test'}
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            <fieldset className="rounded-md border border-zinc-800 p-3">
                                <legend className="px-1 font-mono text-xs text-zinc-500">Mirror (optional)</legend>
                                <div className="flex gap-3">
                                    <select
                                        name="mirror_forge"
                                        className="rounded-md border border-zinc-700 bg-zinc-900 px-2 py-2 font-mono text-sm"
                                    >
                                        <option value="">no mirror</option>
                                        <option value="github">GitHub</option>
                                        <option value="gitlab">GitLab</option>
                                        <option value="bitbucket">Bitbucket</option>
                                        <option value="gitea">Gitea</option>
                                    </select>
                                    <input
                                        name="mirror_remote"
                                        placeholder="owner/repo"
                                        className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                    />
                                    <input
                                        name="mirror_token"
                                        type="password"
                                        placeholder="Access token"
                                        className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                    />
                                </div>
                            </fieldset>
                            {errors.name && <p className="text-sm text-red-400">{errors.name}</p>}
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                            >
                                Create repository
                            </button>
                        </>
                    )}
                </Form>
            </section>

            <section>
                <h2 className="mb-4 text-sm font-medium text-zinc-300">Your repositories</h2>
                {repositories.length === 0 && <p className="text-sm text-zinc-500">No repositories yet.</p>}
                <ul className="space-y-2">
                    {repositories.map((repository) => (
                        <li key={repository.id}>
                            <Link
                                href={`/repositories/${repository.id}`}
                                className="block rounded-md border border-zinc-800 px-4 py-3 hover:border-zinc-600"
                            >
                                <span className="font-mono text-sm text-amber-300">{repository.name}</span>
                                {repository.description && (
                                    <span className="ml-3 text-sm text-zinc-400">{repository.description}</span>
                                )}
                            </Link>
                        </li>
                    ))}
                </ul>
            </section>
        </main>
    );
}
