import { Form, Link } from '@inertiajs/react';

type Comment = { id: number; body: string; author?: { name: string } | null };

type Props = {
    issue: {
        id: number;
        number: number;
        title: string;
        body: string | null;
        state: string;
        comments: Comment[];
        change_requests: { id: number; number: number; title: string; state: string }[];
        author?: { name: string } | null;
    };
    can_write: boolean;
};

export default function Show({ issue, can_write }: Props) {
    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="mt-2 text-xl text-zinc-100">
                #{issue.number} {issue.title}
                <span className="ml-3 rounded bg-zinc-800 px-2 py-0.5 font-mono text-xs text-zinc-400">
                    {issue.state}
                </span>
            </h1>
            {issue.body && <p className="mt-3 whitespace-pre-wrap text-sm text-zinc-400">{issue.body}</p>}

            <div className="mt-6">
                {issue.change_requests.length > 0 ? (
                    <ul className="space-y-1">
                        {issue.change_requests.map((change_request) => (
                            <li key={change_request.id} className="text-sm">
                                <Link
                                    href={`/change-requests/${change_request.id}`}
                                    className="text-amber-300 hover:text-amber-200"
                                >
                                    change request #{change_request.number} {change_request.title}
                                </Link>
                                <span className="ml-2 font-mono text-xs text-zinc-500">{change_request.state}</span>
                            </li>
                        ))}
                    </ul>
                ) : can_write ? (
                    <Form action={`/issues/${issue.id}/change-requests`} method="post">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-amber-500 px-3 py-1.5 text-xs font-medium text-zinc-950 hover:bg-amber-400"
                            >
                                Open change request
                            </button>
                        )}
                    </Form>
                ) : null}
            </div>

            <section className="mt-8 space-y-4">
                {issue.comments.map((comment) => (
                    <div key={comment.id} className="rounded-lg border border-zinc-800 p-4">
                        <p className="font-mono text-xs text-zinc-500">{comment.author?.name ?? 'unknown'}</p>
                        <p className="mt-2 whitespace-pre-wrap text-sm text-zinc-300">{comment.body}</p>
                    </div>
                ))}
            </section>

            {can_write && (
                <>
                    <Form action={`/issues/${issue.id}/comments`} method="post" className="mt-6 space-y-2">
                        {({ processing }) => (
                            <>
                                <textarea
                                    name="body"
                                    rows={3}
                                    placeholder="Add a comment"
                                    className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm"
                                />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-md bg-amber-500 px-4 py-1.5 text-xs font-medium text-zinc-950 hover:bg-amber-400"
                                >
                                    Comment
                                </button>
                            </>
                        )}
                    </Form>

                    <Form action={`/issues/${issue.id}`} method="put" className="mt-6">
                        {({ processing }) => (
                            <>
                                <input type="hidden" name="state" value={issue.state === 'open' ? 'closed' : 'open'} />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="font-mono text-xs text-zinc-500 hover:text-zinc-300"
                                >
                                    {issue.state === 'open' ? 'Close issue' : 'Reopen issue'}
                                </button>
                            </>
                        )}
                    </Form>
                </>
            )}
        </div>
    );
}
