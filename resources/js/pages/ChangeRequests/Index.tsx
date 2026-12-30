import { Link } from '@inertiajs/react';

type ChangeRequest = { id: number; number: number; title: string; state: string };

export default function Index({
    repository,
    change_requests,
}: {
    repository: { name: string };
    change_requests: ChangeRequest[];
}) {
    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="mt-2 font-mono text-xl text-ember-bright">{repository.name} · change requests</h1>
            <ul className="mt-6 space-y-1">
                {change_requests.map((change_request) => (
                    <li key={change_request.id} className="text-sm">
                        <Link href={`/change-requests/${change_request.id}`} className="text-kiln-dim hover:underline">
                            #{change_request.number} {change_request.title}
                        </Link>
                        <span className="ml-2 text-xs text-kiln-muted">{change_request.state}</span>
                    </li>
                ))}
            </ul>
        </div>
    );
}
