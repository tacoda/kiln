import { Link } from '@inertiajs/react';

type Issue = { id: number; number: number; title: string; state: string };

export default function Index({ repository, issues }: { repository: { name: string }; issues: Issue[] }) {
    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="mt-2 font-mono text-xl text-amber-400">{repository.name} · issues</h1>
            <ul className="mt-6 space-y-1">
                {issues.map((issue) => (
                    <li key={issue.id} className="text-sm">
                        <Link href={`/issues/${issue.id}`} className="text-zinc-300 hover:underline">
                            #{issue.number} {issue.title}
                        </Link>
                        <span className="ml-2 text-xs text-zinc-500">{issue.state}</span>
                    </li>
                ))}
            </ul>
        </div>
    );
}
