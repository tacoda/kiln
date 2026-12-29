import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { CopyBox } from '../../components/copy_box';
import { EmptyState } from '../../components/empty_state';
import { Chamber } from '../../components/chamber';
import { CoalBed } from '../../components/coal_bed';
import { StatusBadge } from '../../components/status_badge';

type Build = {
    id: number;
    branch: string;
    sha: string;
    status: string;
    trigger: string;
    workflow_name: string | null;
};
type Issue = { id: number; number: number; title: string; state: string };
type ChangeRequest = { id: number; number: number; title: string; state: string; head_branch: string };

type Branch = {
    name: string;
    is_default: boolean;
    sha: string;
    subject: string;
    author: string;
    date: number;
    ahead: number;
    behind: number;
    latest_run: { id: number; status: string } | null;
    change_requests: { id: number; number: number; state: string; title: string }[];
};

type WorkflowInput = {
    name: string;
    type: string;
    required: boolean;
    default: unknown;
    choices: string[] | null;
    description: string | null;
};

type Workflow = {
    path: string;
    name: string | null;
    triggers: string[];
    manual: boolean;
    inputs: WorkflowInput[];
    error: string | null;
};

type Environment = { id: number; name: string };

type Member = {
    id: number;
    user_id: number;
    role: string;
    user: { name: string; email: string };
};

type Owner = { name: string; email: string };

type Deployment = {
    id: number;
    environment: string;
    sha: string;
    build_id: number;
    approver?: { name: string } | null;
    created_at: string;
};

type Props = {
    repository: { id: number; name: string; description: string | null };
    workflows: Workflow[];
    environments: Environment[];
    deployments: Deployment[];
    members: Member[];
    owner: Owner;
    can_admin: boolean;
    builds: Build[];
    issues: Issue[];
    change_requests: ChangeRequest[];
    can_write: boolean;
    has_ci: boolean;
    clone_url: string;
    trunk: string;
    branches: Branch[];
};

const TABS = ['branches', 'runs', 'workflows', 'deploy', 'issues', 'change requests', 'members', 'mirror'] as const;

export default function Show({
    repository,
    workflows,
    environments,
    deployments,
    members,
    owner,
    can_admin,
    builds,
    issues,
    change_requests,
    can_write,
    has_ci,
    clone_url,
    trunk,
    branches,
}: Props) {
    const initialTab = new URLSearchParams(window.location.search).get('tab');

    const [tab, setTab] = useState<(typeof TABS)[number]>(
        TABS.includes((initialTab ?? '') as (typeof TABS)[number])
            ? (initialTab as (typeof TABS)[number])
            : 'change requests',
    );

    const [branchFilter, setBranchFilter] = useState('');

    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="font-mono text-2xl text-amber-400">{repository.name}</h1>
            {repository.description && <p className="mt-1 text-sm text-zinc-400">{repository.description}</p>}

            <div className="mt-6">
                <CopyBox label="Clone" value={`git clone ${clone_url}`} />
            </div>

            <div className="mt-6">
                <Chamber
                    loads={change_requests.filter((change_request) => change_request.state === 'open')}
                    firings={builds}
                />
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
                {tab === 'branches' && (
                    <>
                        {can_write && (
                            <Form
                                action={`/repositories/${repository.id}/branches`}
                                method="post"
                                className="mb-4 flex flex-wrap items-end gap-2"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <label className="flex-1">
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                branch name
                                            </span>
                                            <input
                                                name="name"
                                                placeholder="feature/my-thing"
                                                className="mt-1 w-full rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                            />
                                        </label>
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">start point</span>
                                            <select
                                                name="start"
                                                defaultValue={trunk}
                                                className="mt-1 rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                            >
                                                {branches.map((branch) => (
                                                    <option key={branch.name} value={branch.name}>
                                                        {branch.name}
                                                    </option>
                                                ))}
                                            </select>
                                        </label>
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="rounded-md bg-amber-500 px-3 py-1.5 font-mono text-xs font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-40"
                                        >
                                            create branch
                                        </button>
                                        {errors.name && <p className="w-full text-xs text-red-400">{errors.name}</p>}
                                        {errors.start && <p className="w-full text-xs text-red-400">{errors.start}</p>}
                                    </>
                                )}
                            </Form>
                        )}
                        {branches.length > 1 && (
                            <input
                                value={branchFilter}
                                onChange={(event) => setBranchFilter(event.target.value)}
                                placeholder="filter branches"
                                className="mb-3 w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-1.5 font-mono text-xs"
                            />
                        )}
                        {branches.length === 0 ? (
                            <EmptyState hint="No branches yet — this repository has no commits." />
                        ) : (
                            <ul className="space-y-1">
                                {branches
                                    .filter((branch) => branch.name.includes(branchFilter))
                                    .map((branch) => (
                                        <li
                                            key={branch.name}
                                            className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-md border border-kiln-border px-3 py-2"
                                        >
                                            <Link
                                                href={`/repositories/${repository.id}/branches/${encodeURIComponent(branch.name)}`}
                                                className="font-mono text-sm text-amber-300 hover:underline"
                                            >
                                                {branch.name}
                                            </Link>
                                            {branch.is_default && (
                                                <span className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-xs text-amber-300">
                                                    default
                                                </span>
                                            )}
                                            <span className="text-sm text-zinc-300">{branch.subject}</span>
                                            <span className="font-mono text-xs text-zinc-600">
                                                {branch.sha.slice(0, 7)}
                                            </span>
                                            <span className="font-mono text-xs text-zinc-500">{branch.author}</span>
                                            <span className="font-mono text-xs text-zinc-600">
                                                {new Date(branch.date * 1000).toLocaleString()}
                                            </span>
                                            <span className="font-mono text-xs text-zinc-500">
                                                +{branch.ahead}/-{branch.behind}
                                            </span>
                                            {branch.latest_run && <StatusBadge status={branch.latest_run.status} />}
                                            {branch.change_requests.map((change_request) => (
                                                <Link
                                                    key={change_request.id}
                                                    href={`/change-requests/${change_request.id}`}
                                                    className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-xs text-zinc-400 hover:text-amber-300"
                                                >
                                                    #{change_request.number} {change_request.state}
                                                </Link>
                                            ))}
                                            {can_write && !branch.is_default && (
                                                <Form
                                                    action={`/repositories/${repository.id}/branches/${encodeURIComponent(branch.name)}`}
                                                    method="delete"
                                                    className="ml-auto"
                                                >
                                                    {({ processing }) => (
                                                        <button
                                                            type="submit"
                                                            disabled={processing}
                                                            className="font-mono text-xs text-zinc-500 hover:text-red-400 disabled:opacity-40"
                                                        >
                                                            delete
                                                        </button>
                                                    )}
                                                </Form>
                                            )}
                                        </li>
                                    ))}
                            </ul>
                        )}
                    </>
                )}

                {tab === 'runs' &&
                    (builds.length === 0 ? (
                        <EmptyState hint="No runs yet — push to the trunk, or run a workflow by hand." />
                    ) : (
                        <ul className="space-y-1">
                            {builds.map((build) => (
                                <li key={build.id} className="flex items-center gap-3 text-sm">
                                    <Link
                                        href={`/builds/${build.id}`}
                                        className="font-mono text-amber-300 hover:underline"
                                    >
                                        run #{build.id}
                                    </Link>
                                    {build.trigger !== 'push' && (
                                        <span className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-xs text-zinc-400">
                                            {build.trigger}
                                        </span>
                                    )}
                                    {build.workflow_name && (
                                        <span className="font-mono text-xs text-zinc-400">{build.workflow_name}</span>
                                    )}
                                    <span className="font-mono text-xs text-zinc-500">{build.branch}</span>
                                    <span className="font-mono text-xs text-zinc-600">{build.sha.slice(0, 7)}</span>
                                    <StatusBadge status={build.status} />
                                </li>
                            ))}
                        </ul>
                    ))}

                {tab === 'workflows' && can_write && (
                    <div className="mb-4 flex justify-end">
                        <Link
                            href={`/repositories/${repository.id}/workflows/new`}
                            className="rounded-md bg-amber-500 px-3 py-1.5 font-mono text-xs font-medium text-zinc-950 hover:bg-amber-400"
                        >
                            new workflow
                        </Link>
                    </div>
                )}

                {tab === 'workflows' &&
                    (workflows.length === 0 ? (
                        <EmptyState hint="No workflows — create one above, or add .kiln/workflows/*.toml." />
                    ) : (
                        <ul className="space-y-3">
                            {workflows.map((workflow) => (
                                <li key={workflow.path} className="rounded-lg border border-zinc-800 p-3">
                                    <div className="flex items-center gap-2">
                                        <span className="text-sm text-zinc-200">{workflow.name ?? workflow.path}</span>
                                        <span className="font-mono text-xs text-zinc-600">{workflow.path}</span>
                                    </div>
                                    <div className="mt-1 flex gap-1">
                                        {workflow.triggers.map((trigger) => (
                                            <span
                                                key={trigger}
                                                className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-xs text-zinc-400"
                                            >
                                                {trigger}
                                            </span>
                                        ))}
                                    </div>
                                    {workflow.error && (
                                        <p className="mt-2 font-mono text-xs text-red-400">{workflow.error}</p>
                                    )}
                                    {workflow.manual && can_write && !workflow.error && (
                                        <div className="mt-3">
                                            <RunForm repositoryId={repository.id} workflow={workflow} />
                                        </div>
                                    )}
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

                {tab === 'deploy' && (
                    <>
                        <section className="mb-6">
                            <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                                what is live where
                            </h3>
                            {deployments.length === 0 ? (
                                <p className="mt-2 font-mono text-xs text-kiln-muted">
                                    nothing deployed yet — a passing deploy job writes the record here.
                                </p>
                            ) : (
                                <ul className="mt-2 space-y-1">
                                    {deployments.map((deployment) => (
                                        <li key={deployment.id} className="flex items-center gap-3 text-sm">
                                            <span className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-xs text-amber-300">
                                                {deployment.environment}
                                            </span>
                                            <Link
                                                href={`/builds/${deployment.build_id}`}
                                                className="font-mono text-xs text-amber-300 hover:underline"
                                            >
                                                run #{deployment.build_id}
                                            </Link>
                                            <span className="font-mono text-xs text-zinc-600">
                                                {deployment.sha.slice(0, 7)}
                                            </span>
                                            {deployment.approver?.name && (
                                                <span className="font-mono text-xs text-zinc-500">
                                                    by {deployment.approver.name}
                                                </span>
                                            )}
                                            <span className="font-mono text-xs text-zinc-600">
                                                {new Date(deployment.created_at).toLocaleString()}
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </section>

                        {can_write && (
                            <section>
                                <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                                    deploy targets
                                </h3>
                                {environments.map((environment) => (
                                    <div key={environment.id} className="mt-3 rounded-lg border border-zinc-800 p-3">
                                        <div className="flex items-center justify-between">
                                            <span className="font-mono text-sm text-zinc-200">{environment.name}</span>
                                            <Form
                                                action={`/repositories/${repository.id}/environments`}
                                                method="delete"
                                                className="flex items-center gap-2"
                                            >
                                                {({ processing }) => (
                                                    <>
                                                        <input type="hidden" name="name" value={environment.name} />
                                                        <button
                                                            type="submit"
                                                            disabled={processing}
                                                            className="font-mono text-xs text-zinc-500 hover:text-red-400 disabled:opacity-40"
                                                        >
                                                            retire
                                                        </button>
                                                    </>
                                                )}
                                            </Form>
                                        </div>
                                        <Form
                                            action={`/repositories/${repository.id}/environments`}
                                            method="post"
                                            className="mt-2 space-y-2"
                                        >
                                            {({ processing }) => (
                                                <>
                                                    <input type="hidden" name="name" value={environment.name} />
                                                    <textarea
                                                        name="variables"
                                                        rows={3}
                                                        placeholder={'KEY=value — one per line, stored encrypted'}
                                                        className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-xs"
                                                    />
                                                    <p className="font-mono text-[10px] text-zinc-500">
                                                        Prefix a line with <code>secret:</code> to mask its value in
                                                        logs. Credential-like names such as TOKEN or PASSWORD are masked
                                                        automatically.
                                                    </p>
                                                    <button
                                                        type="submit"
                                                        disabled={processing}
                                                        className="rounded-md bg-amber-500 px-3 py-1.5 font-mono text-xs font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                                                    >
                                                        save target
                                                    </button>
                                                </>
                                            )}
                                        </Form>
                                    </div>
                                ))}
                                <Form
                                    action={`/repositories/${repository.id}/environments`}
                                    method="post"
                                    className="mt-4 flex gap-2"
                                >
                                    {({ processing }) => (
                                        <>
                                            <input
                                                name="name"
                                                placeholder="environment — e.g. production"
                                                className="rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                            />
                                            <button
                                                type="submit"
                                                disabled={processing}
                                                className="rounded-md border border-zinc-700 px-3 py-2 font-mono text-xs text-zinc-300 hover:border-zinc-500 disabled:opacity-50"
                                            >
                                                add target
                                            </button>
                                        </>
                                    )}
                                </Form>
                            </section>
                        )}
                    </>
                )}

                {tab === 'members' && (
                    <>
                        <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">members</h3>
                        <ul className="mt-3 space-y-2">
                            <li className="flex items-center justify-between rounded-md border border-kiln-border px-3 py-2">
                                <div>
                                    <p className="font-mono text-sm text-kiln-text">{owner.name}</p>
                                    <p className="font-mono text-xs text-kiln-muted">{owner.email}</p>
                                </div>
                                <span className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-xs text-amber-300">
                                    owner
                                </span>
                            </li>
                            {members.map((member) => (
                                <li
                                    key={member.id}
                                    className="flex items-center justify-between rounded-md border border-kiln-border px-3 py-2"
                                >
                                    <div>
                                        <p className="font-mono text-sm text-kiln-text">{member.user.name}</p>
                                        <p className="font-mono text-xs text-kiln-muted">{member.user.email}</p>
                                    </div>
                                    <div className="flex items-center gap-3">
                                        <span className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-xs text-zinc-300">
                                            {member.role}
                                        </span>
                                        {can_admin && (
                                            <Form
                                                action={`/repositories/${repository.id}/members/delete`}
                                                method="post"
                                            >
                                                {({ processing }) => (
                                                    <>
                                                        <input type="hidden" name="user_id" value={member.user_id} />
                                                        <button
                                                            type="submit"
                                                            disabled={processing}
                                                            className="font-mono text-xs text-zinc-500 hover:text-red-400 disabled:opacity-40"
                                                        >
                                                            remove
                                                        </button>
                                                    </>
                                                )}
                                            </Form>
                                        )}
                                    </div>
                                </li>
                            ))}
                            {members.length === 0 && (
                                <li className="font-mono text-xs text-kiln-muted">
                                    No teammates yet — add one by email.
                                </li>
                            )}
                        </ul>

                        {can_admin && (
                            <Form
                                action={`/repositories/${repository.id}/members`}
                                method="post"
                                className="mt-4 flex flex-wrap items-end gap-2"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <label className="flex-1">
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                existing account email
                                            </span>
                                            <input
                                                name="email"
                                                type="email"
                                                placeholder="teammate@example.com"
                                                className="mt-1 w-full rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                            />
                                        </label>
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">role</span>
                                            <select
                                                name="role"
                                                defaultValue="write"
                                                className="mt-1 rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                            >
                                                <option value="read">read</option>
                                                <option value="write">write</option>
                                                <option value="admin">admin</option>
                                            </select>
                                        </label>
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="rounded-md bg-amber-500 px-3 py-1.5 font-mono text-xs font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-40"
                                        >
                                            add member
                                        </button>
                                        {errors.email && <p className="w-full text-xs text-red-400">{errors.email}</p>}
                                    </>
                                )}
                            </Form>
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

function RunForm({ repositoryId, workflow }: { repositoryId: number; workflow: Workflow }) {
    const [values, setValues] = useState<Record<string, string>>(() => {
        const initial: Record<string, string> = {};

        for (const input of workflow.inputs) {
            const initialText = (value: unknown): string => {
                if (typeof value === 'string') return value;
                if (typeof value === 'number' || typeof value === 'boolean') return String(value);
                return value == null ? '' : JSON.stringify(value);
            };

            initial[input.name] = input.default == null ? '' : initialText(input.default);
        }

        return initial;
    });

    const payload = JSON.stringify(
        Object.fromEntries(
            workflow.inputs
                .filter((input) => values[input.name] !== '')
                .map((input) => [
                    input.name,
                    input.type === 'number'
                        ? Number(values[input.name])
                        : input.type === 'boolean'
                          ? values[input.name] === 'true'
                          : values[input.name],
                ]),
        ),
    );

    const field = 'rounded border border-zinc-700 bg-zinc-900 px-2 py-1 font-mono text-xs text-zinc-200';

    return (
        <Form action={`/repositories/${repositoryId}/workflow-runs`} method="post" className="space-y-2">
            {({ processing }) => (
                <>
                    {workflow.inputs.map((input) => (
                        <label
                            key={input.name}
                            className="flex items-center gap-2"
                            title={input.description ?? undefined}
                        >
                            <span className="font-mono text-xs text-zinc-500">{input.name}</span>
                            {input.type === 'choice' ? (
                                <select
                                    className={field}
                                    value={values[input.name]}
                                    onChange={(event) => setValues({ ...values, [input.name]: event.target.value })}
                                >
                                    {(input.choices ?? []).map((choice) => (
                                        <option key={choice}>{choice}</option>
                                    ))}
                                </select>
                            ) : input.type === 'boolean' ? (
                                <select
                                    className={field}
                                    value={values[input.name] || 'false'}
                                    onChange={(event) => setValues({ ...values, [input.name]: event.target.value })}
                                >
                                    <option>true</option>
                                    <option>false</option>
                                </select>
                            ) : (
                                <input
                                    type={input.type === 'number' ? 'number' : 'text'}
                                    className={field}
                                    required={input.required}
                                    value={values[input.name]}
                                    onChange={(event) => setValues({ ...values, [input.name]: event.target.value })}
                                />
                            )}
                        </label>
                    ))}
                    <input type="hidden" name="workflow" value={workflow.path} />
                    <input type="hidden" name="inputs" value={payload} />
                    <button
                        type="submit"
                        disabled={processing}
                        className="rounded-md bg-ember px-4 py-1.5 font-mono text-xs font-medium text-white hover:bg-ember-bright disabled:opacity-40"
                    >
                        Run
                    </button>
                </>
            )}
        </Form>
    );
}
