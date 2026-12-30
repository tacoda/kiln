import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/button';
import { FormField } from '../../components/form_field';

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
            <h1 className="mt-2 break-words text-xl text-kiln-text">
                #{issue.number} {issue.title}
                <span className="ml-3 rounded bg-kiln-surface2 px-2 py-0.5 font-mono text-xs text-kiln-dim">
                    {issue.state}
                </span>
            </h1>
            {issue.body && <p className="mt-3 whitespace-pre-wrap text-sm text-kiln-dim">{issue.body}</p>}

            <div className="mt-6">
                {issue.change_requests.length > 0 ? (
                    <ul className="space-y-1">
                        {issue.change_requests.map((change_request) => (
                            <li key={change_request.id} className="text-sm">
                                <Link
                                    href={`/change-requests/${change_request.id}`}
                                    className="break-words text-ember-bright hover:text-ember-bright"
                                >
                                    change request #{change_request.number} {change_request.title}
                                </Link>
                                <span className="ml-2 font-mono text-xs text-kiln-muted">{change_request.state}</span>
                            </li>
                        ))}
                    </ul>
                ) : can_write ? (
                    <Form action={`/issues/${issue.id}/change-requests`} method="post">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-ember px-3 py-1.5 text-xs font-medium text-kiln-bg hover:bg-ember-bright"
                            >
                                Open change request
                            </button>
                        )}
                    </Form>
                ) : null}
            </div>

            <section className="mt-8 space-y-4">
                {issue.comments.map((comment) => (
                    <div key={comment.id} className="rounded-lg border border-kiln-border p-4">
                        <p className="font-mono text-xs text-kiln-muted">{comment.author?.name ?? 'unknown'}</p>
                        <p className="mt-2 whitespace-pre-wrap text-sm text-kiln-dim">{comment.body}</p>
                    </div>
                ))}
            </section>

            {can_write && (
                <>
                    <Form action={`/issues/${issue.id}/comments`} method="post" className="mt-6 space-y-2">
                        {({ processing }) => (
                            <>
                                <FormField
                                    as="textarea"
                                    name="body"
                                    label="Add a comment"
                                    rows={3}
                                    placeholder="Add a comment"
                                />
                                <Button type="submit" processing={processing} className="px-4 py-1.5 text-xs">
                                    Comment
                                </Button>
                            </>
                        )}
                    </Form>

                    <Form action={`/issues/${issue.id}`} method="put" className="mt-6">
                        {({ processing }) => (
                            <>
                                <input type="hidden" name="state" value={issue.state === 'open' ? 'closed' : 'open'} />
                                <Button type="submit" variant="ghost" processing={processing} className="text-xs">
                                    {issue.state === 'open' ? 'Close issue' : 'Reopen issue'}
                                </Button>
                            </>
                        )}
                    </Form>
                </>
            )}
        </div>
    );
}
