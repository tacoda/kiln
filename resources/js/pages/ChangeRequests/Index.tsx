import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/button';
import { EmptyState } from '../../components/empty_state';
import { FormField } from '../../components/form_field';

type ChangeRequest = { id: number; number: number; title: string; state: string };

type SampleAction = { label: string; method: string; href: string };

type Props = {
    repository: { id: number; name: string };
    change_requests: ChangeRequest[];
    is_sample: boolean;
    sample_action: SampleAction;
};

/// The change requests of one repository. The first-run empty state names the
/// next action — open a change request — and explains the loop, instead of a
/// bare list, and offers the one-click sample alongside it.
export default function Index({ repository, change_requests, sample_action }: Props) {
    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="mt-2 font-mono text-xl text-ember-bright">{repository.name} · change requests</h1>
            {change_requests.length === 0 ? (
                <div className="mt-6">
                    <EmptyState hint="No change requests yet — the loop is: open one, edit a file and commit in the browser to fire the checks, land it on passing evidence.">
                        <Form
                            action={`/repositories/${repository.id}/change-requests`}
                            method="post"
                            className="w-full max-w-md space-y-2 text-left"
                        >
                            {({ processing }) => (
                                <>
                                    <FormField
                                        name="title"
                                        label="Change request title"
                                        placeholder="Change request title — kiln cuts the branch from the base branch"
                                        className="w-full"
                                    />
                                    <Button type="submit" processing={processing} className="px-3 py-1.5 text-xs">
                                        Open change request
                                        <span className="sr-only"> — to open a change request</span>
                                    </Button>
                                </>
                            )}
                        </Form>
                        <Form action={sample_action.href} method="post" className="mt-3">
                            <Button type="submit" variant="secondary" className="px-3 py-1.5 text-xs">
                                {sample_action.label}
                            </Button>
                        </Form>
                    </EmptyState>
                </div>
            ) : (
                <ul className="mt-6 space-y-1">
                    {change_requests.map((change_request) => (
                        <li key={change_request.id} className="text-sm">
                            <Link
                                href={`/change-requests/${change_request.id}`}
                                className="text-kiln-dim hover:underline"
                            >
                                #{change_request.number} {change_request.title}
                            </Link>
                            <span className="ml-2 text-xs text-kiln-muted">{change_request.state}</span>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}
