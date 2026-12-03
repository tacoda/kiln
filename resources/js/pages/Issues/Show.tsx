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
        author?: { name: string } | null;
    };
};

export default function Show({ issue }: Props) {
    return (
        <main className="mx-auto min-h-screen max-w-3xl bg-zinc-950 px-6 py-10 text-zinc-200">
            <Link href="/" className="font-mono text-xs text-zinc-500 hover:text-zinc-300">
                ← kiln
            </Link>
            <h1 className="mt-2 text-xl text-zinc-100">
                #{issue.number} {issue.title}
                <span className="ml-3 rounded bg-zinc-800 px-2 py-0.5 font-mono text-xs text-zinc-400">
                    {issue.state}
                </span>
            </h1>
            {issue.body && <p className="mt-3 whitespace-pre-wrap text-sm text-zinc-400">{issue.body}</p>}

            <section className="mt-8 space-y-4">
                {issue.comments.map((comment) => (
                    <div key={comment.id} className="rounded-lg border border-zinc-800 p-4">
                        <p className="font-mono text-xs text-zinc-500">{comment.author?.name ?? 'unknown'}</p>
                        <p className="mt-2 whitespace-pre-wrap text-sm text-zinc-300">{comment.body}</p>
                    </div>
                ))}
            </section>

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
                    <button
                        type="submit"
                        disabled={processing}
                        className="font-mono text-xs text-zinc-500 hover:text-zinc-300"
                    >
                        {issue.state === 'open' ? 'Close issue' : 'Reopen issue'}
                    </button>
                )}
            </Form>
        </main>
    );
}
