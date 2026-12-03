import { Form, Link } from '@inertiajs/react';

type PullRequest = {
    id: number;
    number: number;
    title: string;
    body: string | null;
    head_branch: string;
    base_branch: string;
    state: string;
    merge_commit_sha: string | null;
};

export default function Show({ pull_request }: { pull_request: PullRequest }) {
    return (
        <main className="mx-auto min-h-screen max-w-3xl bg-zinc-950 px-6 py-10 text-zinc-200">
            <Link href="/" className="font-mono text-xs text-zinc-500 hover:text-zinc-300">
                ← kiln
            </Link>
            <h1 className="mt-2 text-xl text-zinc-100">
                #{pull_request.number} {pull_request.title}
                <span className="ml-3 rounded bg-zinc-800 px-2 py-0.5 font-mono text-xs text-zinc-400">
                    {pull_request.state}
                </span>
            </h1>
            <p className="mt-2 font-mono text-xs text-zinc-500">
                {pull_request.head_branch} → {pull_request.base_branch}
            </p>
            {pull_request.body && <p className="mt-3 whitespace-pre-wrap text-sm text-zinc-400">{pull_request.body}</p>}
            {pull_request.merge_commit_sha && (
                <p className="mt-3 font-mono text-xs text-emerald-400">
                    merged as {pull_request.merge_commit_sha.slice(0, 7)}
                </p>
            )}

            {pull_request.state === 'open' && (
                <Form action={`/pull-requests/${pull_request.id}/merges`} method="post" className="mt-8">
                    {({ processing, errors }) => (
                        <>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-emerald-600 px-4 py-2 text-sm font-medium text-zinc-50 hover:bg-emerald-500 disabled:opacity-50"
                            >
                                Merge pull request
                            </button>
                            {typeof errors.__all__ === 'string' && (
                                <p className="mt-2 text-sm text-red-400">{errors.__all__}</p>
                            )}
                        </>
                    )}
                </Form>
            )}
        </main>
    );
}
