import { Link } from '@inertiajs/react';

type PullRequest = { id: number; number: number; title: string; state: string };

export default function Index({
    repository,
    pull_requests,
}: {
    repository: { name: string };
    pull_requests: PullRequest[];
}) {
    return (
        <main className="mx-auto min-h-screen max-w-3xl bg-zinc-950 px-6 py-10 text-zinc-200">
            <Link href="/" className="font-mono text-xs text-zinc-500 hover:text-zinc-300">
                ← kiln
            </Link>
            <h1 className="mt-2 font-mono text-xl text-amber-400">{repository.name} · pull requests</h1>
            <ul className="mt-6 space-y-1">
                {pull_requests.map((pull_request) => (
                    <li key={pull_request.id} className="text-sm">
                        <Link href={`/pull-requests/${pull_request.id}`} className="text-zinc-300 hover:underline">
                            #{pull_request.number} {pull_request.title}
                        </Link>
                        <span className="ml-2 text-xs text-zinc-500">{pull_request.state}</span>
                    </li>
                ))}
            </ul>
        </main>
    );
}
