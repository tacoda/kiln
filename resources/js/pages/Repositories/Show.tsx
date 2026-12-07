import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { CopyBox } from '../../components/copy_box';
import { EmptyState } from '../../components/empty_state';
import { Chamber } from '../../components/chamber';
import { CoalBed } from '../../components/coal_bed';
import { StatusBadge } from '../../components/status_badge';

type Build = { id: number; branch: string; sha: string; status: string };
type Issue = { id: number; number: number; title: string; state: string };
type ChangeRequest = { id: number; number: number; title: string; state: string; head_branch: string };

type Props = {
    repository: { id: number; name: string; description: string | null };
    builds: Build[];
    issues: Issue[];
    change_requests: ChangeRequest[];
    can_write: boolean;
    has_ci: boolean;
    clone_url: string;
};

const TABS = ['builds', 'issues', 'change requests', 'mirror'] as const;

export default function Show({ repository, builds, issues, change_requests, can_write, has_ci, clone_url }: Props) {
    const [tab, setTab] = useState<(typeof TABS)[number]>('change requests');

    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="font-mono text-2xl text-amber-400">{repository.name}</h1>
            {repository.description && <p className="mt-1 text-sm text-zinc-400">{repository.description}</p>}

            <div className="mt-6">
                <CopyBox label="Clone" value={`git clone ${clone_url}`} />
            </div>

            <div className="mt-6">
                <Chamber loads={change_requests.filter((change_request) => change_request.state === 'open')} firings={builds} />
            </div>

            <div className="mt-6">
                <p className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">the coal bed</p>
                <CoalBed
                    embers={builds.map((build) => ({ id: build.id, status: build.status, title: build.branch }))}
                />
            </div>

            <nav className="mt-8 flex gap-1 border-b border-zinc-800 font-mono text-sm">
                {TABS.map((name) => (
                    <button
                        key={name}
                        type="button"
                        onClick={() => setTab(name)}
                        className={`-mb-px border-b-2 px-3 py-2 capitalize ${
                            tab === name
                                ? 'border-amber-500 text-amber-300'
                                : 'border-transparent text-zinc-500 hover:text-zinc-300'
                        }`}
                    >
                        {name}
                    </button>
                ))}
            </nav>

            <section className="py-5">
                {tab === 'builds' &&
                    (builds.length === 0 ? (
                        <EmptyState hint="No firings yet — push to the trunk to fire one." />
                    ) : (
                        <ul className="space-y-1">
                            {builds.map((build) => (
                                <li key={build.id} className="flex items-center gap-3 text-sm">
                                    <Link
                                        href={`/builds/${build.id}`}
                                        className="font-mono text-amber-300 hover:underline"
                                    >
                                        firing #{build.id}
                                    </Link>
                                    <span className="font-mono text-xs text-zinc-500">{build.branch}</span>
                                    <span className="font-mono text-xs text-zinc-600">{build.sha.slice(0, 7)}</span>
                                    <StatusBadge status={build.status} />
                                </li>
                            ))}
                        </ul>
                    ))}

                {tab === 'issues' && (
                    <>
                        {can_write && (
                            <Form
                                action={`/repositories/${repository.id}/issues`}
                                method="post"
                                className="mb-4 flex gap-2"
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
                        {issues.length === 0 ? (
                            <EmptyState hint="No issues — file one to start a discussion." />
                        ) : (
                            <ul className="space-y-1">
                                {issues.map((issue) => (
                                    <li key={issue.id} className="flex items-center gap-2 text-sm">
                                        <Link href={`/issues/${issue.id}`} className="text-zinc-300 hover:underline">
                                            #{issue.number} {issue.title}
                                        </Link>
                                        <StatusBadge status={issue.state} />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </>
                )}

                {tab === 'change requests' && (
                    <>
                        {can_write && (
                            <Form
                                action={`/repositories/${repository.id}/change-requests`}
                                method="post"
                                className="mb-4 space-y-2"
                            >
                                {({ processing }) => (
                                    <>
                                        <input
                                            name="title"
                                            placeholder="Change request title — kiln cuts the branch from the trunk"
                                            className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-1.5 text-sm"
                                        />
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="rounded-md bg-amber-500 px-3 py-1.5 text-xs font-medium text-zinc-950 hover:bg-amber-400"
                                        >
                                            Open change request
                                        </button>
                                    </>
                                )}
                            </Form>
                        )}
                        {!has_ci && (
                            <p className="mb-3 font-mono text-xs text-amber-400">
                                risk: no CI/CD setup — change requests here cannot land.
                            </p>
                        )}
                        {change_requests.length === 0 ? (
                            <EmptyState hint="No change requests — open one; kiln cuts the branch from the trunk." />
                        ) : (
                            <ul className="space-y-1">
                                {change_requests.map((change_request) => (
                                    <li key={change_request.id} className="flex items-center gap-2 text-sm">
                                        <Link
                                            href={`/change-requests/${change_request.id}`}
                                            className="text-zinc-300 hover:underline"
                                        >
                                            #{change_request.number} {change_request.title}
                                        </Link>
                                        <StatusBadge status={change_request.state} />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </>
                )}

                {tab === 'mirror' && (
                    <Form action={`/repositories/${repository.id}/mirror-syncs`} method="post">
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
            </section>
        </div>
    );
}
