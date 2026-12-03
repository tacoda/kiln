import { Form, Link } from '@inertiajs/react';

type Build = { id: number; branch: string; sha: string; status: string };
type Issue = { id: number; number: number; title: string; state: string };
type PullRequest = { id: number; number: number; title: string; state: string };

type Props = {
    repository: { id: number; name: string; description: string | null };
    builds: Build[];
    issues: Issue[];
    pull_requests: PullRequest[];
    can_write: boolean;
    clone_url: string;
};

function Section({ title, children }: { title: string; children: React.ReactNode }) {
    return (
        <section className="rounded-lg border border-zinc-800 p-5">
            <h2 className="mb-3 font-mono text-xs uppercase tracking-wider text-zinc-500">{title}</h2>
            {children}
        </section>
    );
}

export default function Show({ repository, builds, issues, pull_requests, can_write, clone_url }: Props) {
    return (
        <main className="mx-auto min-h-screen max-w-3xl bg-zinc-950 px-6 py-10 text-zinc-200">
            <Link href="/" className="font-mono text-xs text-zinc-500 hover:text-zinc-300">
                ← kiln
            </Link>
            <h1 className="mt-2 font-mono text-2xl text-amber-400">{repository.name}</h1>
            {repository.description && <p className="mt-1 text-sm text-zinc-400">{repository.description}</p>}

            <div className="mt-8 space-y-6">
                <Section title="Clone">
                    <code className="rounded bg-zinc-900 px-2 py-1 font-mono text-sm text-amber-200">
                        git clone {clone_url}
                    </code>
                    {can_write && (
                        <Form action={`/repositories/${repository.id}/mirror-syncs`} method="post" className="mt-3">
                            {({ processing }) => (
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-md border border-zinc-700 px-3 py-1.5 font-mono text-xs text-zinc-300 hover:border-zinc-500"
                                >
                                    Sync mirror now
                                </button>
                            )}
                        </Form>
                    )}
                </Section>

                <Section title="Builds">
                    {builds.length === 0 && (
                        <p className="text-sm text-zinc-500">No builds yet. Push to trigger one.</p>
                    )}
                    <ul className="space-y-1">
                        {builds.map((build) => (
                            <li key={build.id} className="flex items-center gap-3 text-sm">
                                <Link href={`/builds/${build.id}`} className="font-mono text-amber-300 hover:underline">
                                    #{build.id}
                                </Link>
                                <span className="font-mono text-xs text-zinc-500">{build.branch}</span>
                                <span
                                    className={
                                        build.status === 'succeeded'
                                            ? 'text-emerald-400'
                                            : build.status === 'failed'
                                              ? 'text-red-400'
                                              : 'text-zinc-400'
                                    }
                                >
                                    {build.status}
                                </span>
                            </li>
                        ))}
                    </ul>
                </Section>

                <Section title="Issues">
                    {can_write && (
                        <Form
                            action={`/repositories/${repository.id}/issues`}
                            method="post"
                            className="mb-3 flex gap-2"
                        >
                            {({ processing }) => (
                                <>
                                    <input
                                        name="title"
                                        placeholder="Issue title"
                                        className="flex-1 rounded-md border border-zinc-700 bg-zinc-900 px-3 py-1.5 text-sm"
                                    />
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded-md bg-amber-500 px-3 py-1.5 text-xs font-medium text-zinc-950 hover:bg-amber-400"
                                    >
                                        File
                                    </button>
                                </>
                            )}
                        </Form>
                    )}
                    {issues.length === 0 && <p className="text-sm text-zinc-500">No issues.</p>}
                    <ul className="space-y-1">
                        {issues.map((issue) => (
                            <li key={issue.id} className="text-sm">
                                <Link href={`/issues/${issue.id}`} className="text-zinc-300 hover:underline">
                                    #{issue.number} {issue.title}
                                </Link>
                                <span className="ml-2 text-xs text-zinc-500">{issue.state}</span>
                            </li>
                        ))}
                    </ul>
                </Section>

                <Section title="Pull requests">
                    {pull_requests.length === 0 && <p className="text-sm text-zinc-500">No pull requests.</p>}
                    <ul className="space-y-1">
                        {pull_requests.map((pull_request) => (
                            <li key={pull_request.id} className="text-sm">
                                <Link
                                    href={`/pull-requests/${pull_request.id}`}
                                    className="text-zinc-300 hover:underline"
                                >
                                    #{pull_request.number} {pull_request.title}
                                </Link>
                                <span className="ml-2 text-xs text-zinc-500">{pull_request.state}</span>
                            </li>
                        ))}
                    </ul>
                </Section>
            </div>
        </main>
    );
}
