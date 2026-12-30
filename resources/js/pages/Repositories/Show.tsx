import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { CopyBox } from '../../components/copy_box';
import { EmptyState } from '../../components/empty_state';
import { Chamber } from '../../components/chamber';
import { Button } from '../../components/button';
import { CoalBed } from '../../components/coal_bed';
import { ConfirmForm } from '../../components/confirm_form';
import { FormField } from '../../components/form_field';
import { RepositoryTabs, REPOSITORY_TABS } from '../../components/repository_tabs';
import { SampleChecklist } from '../../components/sample_checklist';
import { StatusBadge } from '../../components/status_badge';
import { WorkflowRunForm } from '../../components/workflow_run_form';
import type { WorkflowInput } from '../../components/workflow_run_form';

type Build = {
    id: number;
    branch: string;
    sha: string;
    status: string;
    trigger: string;
    workflow_name: string | null;
    workflow_path: string | null;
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

type Workflow = {
    path: string;
    name: string | null;
    triggers: string[];
    manual: boolean;
    inputs: WorkflowInput[];
    error: string | null;
    paused: boolean;
};

/// The write-only projection of one deploy-target key (D4/K1): its name, its
/// masked/plain flag and its last-updated stamp — never its value.
type EnvironmentKey = { name: string; masked: boolean; updated_at: string };

/// The write-only projection of a deploy target: per-key names, flags and
/// last-updated metadata plus the row timestamps. No value ever rides this
/// prop, so none can reach the browser.
type Environment = {
    id: number;
    repository_id: number;
    name: string;
    keys: EnvironmentKey[];
    created_at: string;
    updated_at: string;
};

type Member = {
    id: number;
    user_id: number;
    role: string;
    user: { name: string; email: string };
};

type Owner = { name: string; email: string };

type SharedProps = { auth: { user: { id: number; name: string; email: string } | null } };

type TreeEntry = { name: string; path: string; is_dir: boolean; size: number | null };
type CodeTree = { ref: string; entries: TreeEntry[] };

type Deployment = {
    id: number;
    environment: string;
    sha: string;
    build_id: number;
    approver?: { name: string } | null;
    created_at: string;
};

type Mirror = {
    forge: string;
    remote: string;
    branch: string;
    enabled: boolean;
    last_synced_at: string | null;
    last_error: string | null;
};

type SampleAction = { label: string; method: string; href: string };

type Props = {
    repository: { id: number; user_id: number; name: string; description: string | null; archived: boolean };
    is_sample: boolean;
    sample_action: SampleAction;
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
    default_branch: string;
    branches: Branch[];
    mirror: Mirror | null;
    code: CodeTree;
    llm_provider: string | null;
    llm_base_url: string | null;
    llm_model: string | null;
    llm_api_key_set: boolean;
    llm_test_ok: boolean | null;
    llm_test_error: string | null;
};

// Repository tabs use the shared vocabulary and live in the URL as ?tab=code,
// ?tab=changes, ?tab=issues, ?tab=runs, ?tab=workflows, ?tab=deploys,
// ?tab=members (plus branches and mirror, which exist as surfaces).
// History is its own page; Settings joins the page tabs for admins. The
// code browser (#7) has landed: Code is a tab and the default.
const PAGE_TABS = [...REPOSITORY_TABS.filter((tab) => tab.key !== 'history'), { key: 'settings', label: 'Settings' }];
const DEFAULT_TAB = 'code';

export default function Show({
    repository,
    is_sample,
    sample_action,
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
    default_branch,
    branches,
    mirror,
    code,
    llm_provider,
    llm_base_url,
    llm_model,
    llm_api_key_set,
    llm_test_ok,
    llm_test_error,
}: Props) {
    // The tab lives in the URL, so it is linkable, deep links work, and
    // reload/back/forward preserve it. Read from the Inertia page URL so the
    // component re-renders on history navigation.
    const pageUrl = usePage().url;
    const param = new URLSearchParams(pageUrl.split('?')[1] ?? '').get('tab');
    // The Settings tab is admin-only; for everyone else it is absent.
    const tabs = can_admin ? PAGE_TABS : PAGE_TABS.filter((t) => t.key !== 'settings');
    const tab = tabs.some((t) => t.key === param) ? (param as string) : DEFAULT_TAB;

    const { auth } = usePage<SharedProps>().props;
    const isOwner = auth.user?.id === repository.user_id;

    const [branchFilter, setBranchFilter] = useState('');
    const [confirmDelete, setConfirmDelete] = useState('');

    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="break-all font-mono text-2xl text-ember-bright">{repository.name}</h1>
            {repository.description && (
                <p className="mt-1 break-words text-sm text-kiln-dim">{repository.description}</p>
            )}

            {repository.archived && (
                <p className="mt-3 rounded-md border border-kiln-border-bright bg-kiln-surface2 px-3 py-2 font-mono text-xs text-ember-bright">
                    archived — this repository is read-only. Unarchive it in Settings to make changes.
                </p>
            )}

            {is_sample && (
                <div className="mt-6">
                    <SampleChecklist repositoryId={repository.id} />
                </div>
            )}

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

            <RepositoryTabs repositoryId={repository.id} active={tab} tabs={tabs} className="mt-8" />

            <section className="py-5">
                {tab === 'code' && (
                    <>
                        <div className="mb-3 flex flex-wrap items-center gap-2">
                            <span className="font-mono text-xs text-kiln-muted">browsing</span>
                            <Link
                                href={`/repositories/${repository.id}/commits/${encodeURIComponent(code.ref)}`}
                                className="break-all rounded border border-kiln-border px-1.5 py-0.5 font-mono text-xs text-kiln-dim hover:border-ember hover:text-ember-bright"
                            >
                                {code.ref} · commits
                            </Link>
                            {branches
                                .filter((branch) => branch.name !== code.ref)
                                .map((branch) => (
                                    <Link
                                        key={branch.name}
                                        href={`/repositories/${repository.id}/code?ref=${encodeURIComponent(branch.name)}`}
                                        className="break-all rounded border border-kiln-border px-1.5 py-0.5 font-mono text-xs text-kiln-dim hover:border-ember hover:text-ember-bright"
                                    >
                                        {branch.name}
                                        {branch.is_default && ' (default)'}
                                    </Link>
                                ))}
                        </div>
                        {code.entries.length === 0 ? (
                            <EmptyState hint="No files yet — this repository has no commits on its default branch." />
                        ) : (
                            <ul className="divide-y divide-kiln-border rounded-lg border border-kiln-border">
                                {code.entries.map((entry) => (
                                    <li key={entry.path}>
                                        <Link
                                            href={`/repositories/${repository.id}/code/${encodeURIComponent(entry.path)}`}
                                            className="flex items-center gap-3 px-3 py-2 hover:bg-kiln-surface2"
                                        >
                                            <span
                                                className={`min-w-0 break-all font-mono text-sm ${entry.is_dir ? 'text-ember-bright' : 'text-kiln-text'}`}
                                            >
                                                {entry.name}
                                                {entry.is_dir && <span className="text-kiln-muted">/</span>}
                                            </span>
                                            {!entry.is_dir && entry.size != null && (
                                                <span className="ml-auto shrink-0 font-mono text-xs text-kiln-muted">
                                                    {entry.size} B
                                                </span>
                                            )}
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </>
                )}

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
                                            <span className="font-mono text-[10px] text-kiln-muted">branch name</span>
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
                                                defaultValue={default_branch}
                                                className="mt-1 rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                            >
                                                {branches.map((branch) => (
                                                    <option key={branch.name} value={branch.name}>
                                                        {branch.name}
                                                    </option>
                                                ))}
                                            </select>
                                        </label>
                                        <Button type="submit" processing={processing}>
                                            create branch
                                        </Button>
                                        {errors.name && (
                                            <p className="w-full text-xs text-kiln-danger">{errors.name}</p>
                                        )}
                                        {errors.start && (
                                            <p className="w-full text-xs text-kiln-danger">{errors.start}</p>
                                        )}
                                    </>
                                )}
                            </Form>
                        )}
                        {branches.length > 1 && (
                            <FormField
                                name="branchFilter"
                                label="filter branches"
                                value={branchFilter}
                                onChange={(event) => setBranchFilter(event.target.value)}
                                placeholder="filter branches"
                                className="mb-3 w-full"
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
                                                className="break-all font-mono text-sm text-ember-bright hover:underline"
                                            >
                                                {branch.name}
                                            </Link>
                                            {branch.is_default && (
                                                <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-ember-bright">
                                                    default
                                                </span>
                                            )}
                                            <span className="text-sm text-kiln-dim">{branch.subject}</span>
                                            <span className="font-mono text-xs text-kiln-muted">
                                                {branch.sha.slice(0, 7)}
                                            </span>
                                            <span className="font-mono text-xs text-kiln-muted">{branch.author}</span>
                                            <span className="font-mono text-xs text-kiln-muted">
                                                {new Date(branch.date * 1000).toLocaleString()}
                                            </span>
                                            <span className="font-mono text-xs text-kiln-muted">
                                                +{branch.ahead}/-{branch.behind}
                                            </span>
                                            {branch.latest_run && <StatusBadge status={branch.latest_run.status} />}
                                            {branch.change_requests.map((change_request) => (
                                                <Link
                                                    key={change_request.id}
                                                    href={`/change-requests/${change_request.id}`}
                                                    className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim hover:text-ember-bright"
                                                >
                                                    #{change_request.number} {change_request.state}
                                                </Link>
                                            ))}
                                            {can_write && !branch.is_default && (
                                                <ConfirmForm
                                                    action={`/repositories/${repository.id}/branches/${encodeURIComponent(branch.name)}`}
                                                    method="delete"
                                                    title={`Delete branch ${branch.name}?`}
                                                    body="Deletes the branch from the repository. Change requests and runs that cite it stay on the record. This cannot be undone."
                                                    confirmLabel="delete branch"
                                                    label="delete"
                                                    variant="ghost"
                                                    className="ml-auto"
                                                />
                                            )}
                                        </li>
                                    ))}
                            </ul>
                        )}
                    </>
                )}

                {tab === 'runs' &&
                    (builds.length === 0 ? (
                        <EmptyState hint="No runs yet — open a change request and commit in the browser to fire checks, or run a workflow by hand.">
                            <SampleActionButton action={sample_action} />
                        </EmptyState>
                    ) : (
                        <ul className="space-y-1">
                            {builds.map((build) => (
                                <li key={build.id} className="flex flex-wrap items-center gap-3 text-sm">
                                    <Link
                                        href={`/builds/${build.id}`}
                                        className="shrink-0 font-mono text-ember-bright hover:underline"
                                    >
                                        run #{build.id}
                                    </Link>
                                    {build.trigger !== 'push' && (
                                        <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim">
                                            {build.trigger}
                                        </span>
                                    )}
                                    {build.workflow_path && (
                                        <Link
                                            href={`/repositories/${repository.id}/workflows/${build.workflow_path}`}
                                            className="font-mono text-xs text-kiln-dim hover:text-ember-bright hover:underline"
                                        >
                                            {build.workflow_name ?? build.workflow_path}
                                        </Link>
                                    )}
                                    <span className="break-all font-mono text-xs text-kiln-muted">{build.branch}</span>
                                    <span className="font-mono text-xs text-kiln-muted">{build.sha.slice(0, 7)}</span>
                                    <StatusBadge status={build.status} />
                                </li>
                            ))}
                        </ul>
                    ))}

                {tab === 'workflows' && can_write && (
                    <div className="mb-4 flex justify-end">
                        <Link
                            href={`/repositories/${repository.id}/workflows/new`}
                            className="rounded-md bg-ember px-3 py-1.5 font-mono text-xs font-medium text-kiln-bg hover:bg-ember-bright"
                        >
                            new workflow
                        </Link>
                    </div>
                )}

                {tab === 'workflows' &&
                    (workflows.length === 0 ? (
                        <EmptyState hint="No workflows — create one above, add .kiln/workflows/*.toml, or try the sample repository.">
                            <SampleActionButton action={sample_action} />
                        </EmptyState>
                    ) : (
                        <ul className="space-y-3">
                            {workflows.map((workflow) => (
                                <li key={workflow.path} className="rounded-lg border border-kiln-border p-3">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Link
                                            href={`/repositories/${repository.id}/workflows/${workflow.path}`}
                                            className="break-words text-sm text-kiln-text hover:text-ember-bright hover:underline"
                                        >
                                            {workflow.name ?? workflow.path}
                                        </Link>
                                        <span className="min-w-0 break-all font-mono text-xs text-kiln-muted">
                                            {workflow.path}
                                        </span>
                                        {workflow.paused && (
                                            <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim">
                                                paused
                                            </span>
                                        )}
                                        {can_write && !workflow.error && (
                                            <Link
                                                href={`/repositories/${repository.id}/workflows/edit/${workflow.path}`}
                                                className="ml-auto rounded-md border border-kiln-border-bright bg-kiln-surface px-2 py-0.5 font-mono text-xs text-kiln-dim hover:border-ember hover:text-ember-bright"
                                            >
                                                edit
                                            </Link>
                                        )}
                                    </div>
                                    <div className="mt-1 flex gap-1">
                                        {workflow.triggers.map((trigger) => (
                                            <span
                                                key={trigger}
                                                className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim"
                                            >
                                                {trigger}
                                            </span>
                                        ))}
                                    </div>
                                    {workflow.error && (
                                        <p className="mt-2 font-mono text-xs text-kiln-danger">{workflow.error}</p>
                                    )}
                                    {workflow.manual && can_write && !workflow.error && (
                                        <div className="mt-3">
                                            <WorkflowRunForm
                                                repositoryId={repository.id}
                                                workflow={workflow}
                                                branches={branches}
                                                defaultBranch={default_branch}
                                                disabled={workflow.paused}
                                                disabledReason={
                                                    workflow.paused
                                                        ? 'this workflow is paused — open its page to resume it'
                                                        : undefined
                                                }
                                            />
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
                                className="mb-4 flex flex-wrap gap-2"
                            >
                                {({ processing }) => (
                                    <>
                                        <FormField
                                            name="title"
                                            label="Issue title"
                                            placeholder="Issue title"
                                            className="min-w-0 flex-1"
                                        />
                                        <Button type="submit" processing={processing} className="px-3 py-1.5 text-xs">
                                            File
                                        </Button>
                                    </>
                                )}
                            </Form>
                        )}
                        {issues.length === 0 ? (
                            <EmptyState hint="No issues — file one to start a discussion." />
                        ) : (
                            <ul className="space-y-1">
                                {issues.map((issue) => (
                                    <li key={issue.id} className="flex flex-wrap items-center gap-2 text-sm">
                                        <Link
                                            href={`/issues/${issue.id}`}
                                            className="min-w-0 break-words text-kiln-dim hover:underline"
                                        >
                                            #{issue.number} {issue.title}
                                        </Link>
                                        <StatusBadge status={issue.state} />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </>
                )}

                {tab === 'changes' && (
                    <>
                        {can_write && (
                            <Form
                                action={`/repositories/${repository.id}/change-requests`}
                                method="post"
                                className="mb-4 space-y-2"
                            >
                                {({ processing }) => (
                                    <>
                                        <FormField
                                            name="title"
                                            label="Change request title"
                                            placeholder="Change request title — kiln cuts the branch from the base branch"
                                            className=""
                                        />
                                        <div className="flex flex-wrap items-center gap-2">
                                            <label className="flex items-center gap-1 font-mono text-[10px] text-zinc-500">
                                                base
                                                <select
                                                    name="base_branch"
                                                    defaultValue={default_branch}
                                                    className="min-w-0 max-w-full rounded border border-zinc-700 bg-zinc-900 px-2 py-1 font-mono text-xs text-zinc-200"
                                                >
                                                    {branches.map((branch) => (
                                                        <option key={branch.name} value={branch.name}>
                                                            {branch.name}
                                                        </option>
                                                    ))}
                                                </select>
                                            </label>
                                            <label className="flex items-center gap-1 font-mono text-[10px] text-zinc-500">
                                                head
                                                <select
                                                    name="head_branch"
                                                    defaultValue=""
                                                    className="min-w-0 max-w-full rounded border border-zinc-700 bg-zinc-900 px-2 py-1 font-mono text-xs text-zinc-200"
                                                >
                                                    <option value="">new branch (change/N) from base</option>
                                                    {branches.map((branch) => (
                                                        <option key={branch.name} value={branch.name}>
                                                            existing: {branch.name}
                                                        </option>
                                                    ))}
                                                </select>
                                            </label>
                                        </div>
                                        <Button type="submit" processing={processing} className="px-3 py-1.5 text-xs">
                                            Open change request
                                        </Button>
                                    </>
                                )}
                            </Form>
                        )}
                        {!has_ci && (
                            <p className="mb-3 font-mono text-xs text-ember-bright">
                                risk: no CI/CD setup — change requests here cannot land.
                            </p>
                        )}
                        {change_requests.length === 0 ? (
                            <EmptyState hint="No change requests — open one; kiln cuts the branch from the base branch, and your first browser commit fires the checks.">
                                <SampleActionButton action={sample_action} />
                            </EmptyState>
                        ) : (
                            <ul className="space-y-1">
                                {change_requests.map((change_request) => (
                                    <li key={change_request.id} className="flex flex-wrap items-center gap-2 text-sm">
                                        <Link
                                            href={`/change-requests/${change_request.id}`}
                                            className="min-w-0 break-words text-kiln-dim hover:underline"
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

                {tab === 'deploys' && (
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
                                        <li key={deployment.id} className="flex flex-wrap items-center gap-3 text-sm">
                                            <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-ember-bright">
                                                {deployment.environment}
                                            </span>
                                            <Link
                                                href={`/builds/${deployment.build_id}`}
                                                className="font-mono text-xs text-ember-bright hover:underline"
                                            >
                                                run #{deployment.build_id}
                                            </Link>
                                            <span className="font-mono text-xs text-kiln-muted">
                                                {deployment.sha.slice(0, 7)}
                                            </span>
                                            {deployment.approver?.name && (
                                                <span className="font-mono text-xs text-kiln-muted">
                                                    by {deployment.approver.name}
                                                </span>
                                            )}
                                            <span className="font-mono text-xs text-kiln-muted">
                                                {new Date(deployment.created_at).toLocaleString()}
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </section>

                        {can_admin && (
                            <section>
                                <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                                    deploy targets
                                </h3>
                                <DeployTargets repositoryId={repository.id} environments={environments} />
                            </section>
                        )}
                    </>
                )}

                {tab === 'members' && (
                    <>
                        <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">members</h3>
                        <ul className="mt-3 space-y-2">
                            <li className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-kiln-border px-3 py-2">
                                <div className="min-w-0">
                                    <p className="break-words font-mono text-sm text-kiln-text">{owner.name}</p>
                                    <p className="break-all font-mono text-xs text-kiln-muted">{owner.email}</p>
                                </div>
                                <span className="shrink-0 rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-ember-bright">
                                    owner
                                </span>
                            </li>
                            {members.map((member) => (
                                <li
                                    key={member.id}
                                    className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-kiln-border px-3 py-2"
                                >
                                    <div className="min-w-0">
                                        <p className="break-words font-mono text-sm text-kiln-text">
                                            {member.user.name}
                                        </p>
                                        <p className="break-all font-mono text-xs text-kiln-muted">
                                            {member.user.email}
                                        </p>
                                    </div>
                                    <div className="flex shrink-0 items-center gap-3">
                                        <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim">
                                            {member.role}
                                        </span>
                                        {can_admin && (
                                            <ConfirmForm
                                                action={`/repositories/${repository.id}/members/delete`}
                                                title={`Remove ${member.user.name}?`}
                                                body="Removes them from the repository immediately; their past actions stay on the record. This cannot be undone."
                                                confirmLabel="remove member"
                                                label="remove"
                                                variant="ghost"
                                                buttonClassName="font-mono text-xs text-kiln-muted hover:text-kiln-danger"
                                            >
                                                <input type="hidden" name="user_id" value={member.user_id} />
                                            </ConfirmForm>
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
                                        <Button type="submit" processing={processing} className="px-3 py-1.5 text-xs">
                                            add member
                                        </Button>
                                        {errors.email && (
                                            <p className="w-full text-xs text-kiln-danger">{errors.email}</p>
                                        )}
                                    </>
                                )}
                            </Form>
                        )}
                    </>
                )}

                {tab === 'mirror' && (
                    <>
                        {!mirror ? (
                            <EmptyState hint="No mirror — configure one in Settings to keep a second forge in sync." />
                        ) : (
                            <ul className="space-y-1">
                                <li className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-md border border-kiln-border px-3 py-2 text-sm">
                                    <span className="font-mono text-ember-bright">{mirror.forge}</span>
                                    <span className="font-mono text-xs text-kiln-dim">{mirror.remote}</span>
                                    <span className="font-mono text-xs text-kiln-muted">branch {mirror.branch}</span>
                                    <span
                                        className={`rounded px-1.5 py-0.5 font-mono text-xs ${mirror.enabled ? 'bg-kiln-surface2 text-ember-bright' : 'bg-kiln-surface2 text-kiln-muted'}`}
                                    >
                                        {mirror.enabled ? 'enabled' : 'disabled'}
                                    </span>
                                </li>
                                <li className="rounded-md border border-kiln-border px-3 py-2 font-mono text-xs text-kiln-muted">
                                    {mirror.last_error ? (
                                        <span className="text-kiln-danger">last sync failed: {mirror.last_error}</span>
                                    ) : mirror.last_synced_at ? (
                                        <>last synced {new Date(mirror.last_synced_at).toLocaleString()}</>
                                    ) : (
                                        <>never synced</>
                                    )}
                                </li>
                            </ul>
                        )}
                        {mirror?.enabled && (
                            <Form action={`/repositories/${repository.id}/mirror-syncs`} method="post" className="mt-3">
                                {({ processing }) => (
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded-md border border-kiln-border-bright px-3 py-1.5 font-mono text-xs text-kiln-dim hover:border-ember"
                                    >
                                        Sync mirror now
                                    </button>
                                )}
                            </Form>
                        )}
                    </>
                )}

                {tab === 'settings' && can_admin && (
                    <>
                        <section className="mb-8">
                            <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">general</h3>
                            <Form
                                action={`/repositories/${repository.id}/settings`}
                                method="post"
                                className="mt-3 space-y-2"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <FormField
                                            name="name"
                                            label="Name"
                                            defaultValue={repository.name}
                                            className="[&_input]:font-mono"
                                        />
                                        <FormField
                                            as="textarea"
                                            name="description"
                                            label="Description"
                                            rows={2}
                                            defaultValue={repository.description ?? ''}
                                        />
                                        <Button type="submit" processing={processing} className="px-3 py-1.5 text-xs">
                                            save
                                        </Button>
                                        {errors.name && <p className="text-xs text-kiln-danger">{errors.name}</p>}
                                    </>
                                )}
                            </Form>
                        </section>

                        <section className="mb-8">
                            <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                                default branch
                            </h3>
                            <Form
                                action={`/repositories/${repository.id}/settings`}
                                method="post"
                                className="mt-3 flex flex-wrap items-end gap-2"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <label className="flex-1">
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                default branch
                                            </span>
                                            <select
                                                name="default_branch"
                                                defaultValue={default_branch}
                                                className="mt-1 w-full rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                            >
                                                {branches.map((branch) => (
                                                    <option key={branch.name} value={branch.name}>
                                                        {branch.name}
                                                    </option>
                                                ))}
                                            </select>
                                        </label>
                                        <Button type="submit" processing={processing} className="px-3 py-1.5 text-xs">
                                            change default
                                        </Button>
                                        {errors.default_branch && (
                                            <p className="w-full text-xs text-kiln-danger">{errors.default_branch}</p>
                                        )}
                                    </>
                                )}
                            </Form>
                            <p className="mt-2 font-mono text-[10px] text-kiln-muted">
                                changing the default branch changes where change requests land and which branch mirrors
                                sync by default. Direct pushes to the new default stay blocked.
                            </p>
                        </section>

                        <section className="mb-8">
                            <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                                agent provider
                            </h3>
                            <p className="mt-2 text-xs text-kiln-dim">
                                Workflow agent steps and dispatched agents on this repository use this provider first,
                                falling back to each member's own credential. The key is stored encrypted and is never
                                shown again.
                            </p>
                            <p className="mt-2 font-mono text-[10px] text-kiln-muted">
                                Stored: provider {llm_provider ?? 'none'} · base URL {llm_base_url ?? 'default'} · model{' '}
                                {llm_model ?? 'default'} · key {llm_api_key_set ? 'set' : 'not set'}
                            </p>
                            {llm_test_ok !== null && (
                                <p
                                    className={`mt-2 font-mono text-xs ${llm_test_ok ? 'text-kiln-success' : 'text-kiln-danger'}`}
                                >
                                    {llm_test_ok
                                        ? 'Connection OK — the base URL, key and model answered.'
                                        : `Connection failed: ${llm_test_error ?? 'unknown error'}`}
                                </p>
                            )}
                            <Form
                                action={`/repositories/${repository.id}/settings/llm/test`}
                                method="post"
                                className="mt-3"
                            >
                                {({ processing }) => (
                                    <Button
                                        type="submit"
                                        processing={processing}
                                        variant="ghost"
                                        className="px-3 py-1.5 text-xs"
                                    >
                                        test connection
                                    </Button>
                                )}
                            </Form>
                            <Form
                                action={`/repositories/${repository.id}/settings/llm`}
                                method="post"
                                className="mt-3 space-y-2"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <FormField
                                            as="select"
                                            name="provider"
                                            label="Provider"
                                            defaultValue="anthropic"
                                        >
                                            <option value="anthropic">Anthropic-compatible</option>
                                        </FormField>
                                        <FormField
                                            name="base_url"
                                            label="Base URL (optional)"
                                            defaultValue={llm_base_url ?? ''}
                                            placeholder="https://gateway.example"
                                        />
                                        <FormField
                                            name="api_key"
                                            type="password"
                                            label="API key"
                                            hint={llm_api_key_set ? 'Leave empty to keep the stored key' : undefined}
                                            placeholder={llm_api_key_set ? 'API key (leave empty to keep)' : 'API key'}
                                            error={errors.api_key}
                                        />
                                        <FormField
                                            name="model"
                                            label="Model (optional)"
                                            defaultValue={llm_model ?? ''}
                                            placeholder="claude-sonnet-4-5"
                                        />
                                        <div className="flex flex-wrap gap-2">
                                            <Button
                                                type="submit"
                                                processing={processing}
                                                className="px-3 py-1.5 text-xs"
                                            >
                                                connect provider
                                            </Button>
                                        </div>
                                    </>
                                )}
                            </Form>
                            {llm_api_key_set && (
                                <Form
                                    action={`/repositories/${repository.id}/settings/llm/clear`}
                                    method="post"
                                    className="mt-2"
                                >
                                    {({ processing }) => (
                                        <Button
                                            type="submit"
                                            processing={processing}
                                            variant="ghost"
                                            className="px-3 py-1.5 text-xs text-kiln-muted hover:text-kiln-danger"
                                        >
                                            clear stored key
                                        </Button>
                                    )}
                                </Form>
                            )}
                        </section>

                        <section className="mb-8">
                            <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">mirror</h3>
                            {mirror && (
                                <ul className="mt-3 space-y-1">
                                    <li className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-md border border-kiln-border px-3 py-2 text-sm">
                                        <span className="font-mono text-ember-bright">{mirror.forge}</span>
                                        <span className="font-mono text-xs text-kiln-dim">{mirror.remote}</span>
                                        <span className="font-mono text-xs text-kiln-muted">
                                            branch {mirror.branch}
                                        </span>
                                        <span
                                            className={`rounded px-1.5 py-0.5 font-mono text-xs ${mirror.enabled ? 'bg-kiln-surface2 text-ember-bright' : 'bg-kiln-surface2 text-kiln-muted'}`}
                                        >
                                            {mirror.enabled ? 'enabled' : 'disabled'}
                                        </span>
                                    </li>
                                    <li className="rounded-md border border-kiln-border px-3 py-2 font-mono text-xs text-kiln-muted">
                                        {mirror.last_error ? (
                                            <span className="text-kiln-danger">
                                                last sync failed: {mirror.last_error}
                                            </span>
                                        ) : mirror.last_synced_at ? (
                                            <>last synced {new Date(mirror.last_synced_at).toLocaleString()}</>
                                        ) : (
                                            <>never synced</>
                                        )}
                                    </li>
                                </ul>
                            )}
                            <Form
                                action={`/repositories/${repository.id}/mirrors`}
                                method="post"
                                className="mt-3 space-y-2"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">forge</span>
                                            <select
                                                name="forge"
                                                defaultValue={mirror?.forge ?? 'github'}
                                                className="mt-1 rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                            >
                                                <option value="github">github</option>
                                                <option value="gitlab">gitlab</option>
                                                <option value="bitbucket">bitbucket</option>
                                                <option value="gitea">gitea</option>
                                            </select>
                                        </label>
                                        <FormField
                                            name="remote"
                                            label="Remote (host/owner/repo)"
                                            defaultValue={mirror?.remote ?? ''}
                                            placeholder="github.com/acme/widgets"
                                            className="[&_input]:font-mono"
                                        />
                                        <FormField
                                            name="branch"
                                            label="Branch"
                                            defaultValue={mirror?.branch ?? ''}
                                            placeholder={`defaults to ${default_branch}`}
                                            className="[&_input]:font-mono"
                                        />
                                        <FormField
                                            name="token"
                                            type="password"
                                            label="Token"
                                            placeholder={mirror ? 'leave empty to keep the stored token' : 'required'}
                                            className="[&_input]:font-mono"
                                        />
                                        <Button type="submit" processing={processing} className="px-3 py-1.5 text-xs">
                                            {mirror ? 'save mirror' : 'create mirror'}
                                        </Button>
                                        {errors.forge && <p className="text-xs text-kiln-danger">{errors.forge}</p>}
                                        {errors.remote && <p className="text-xs text-kiln-danger">{errors.remote}</p>}
                                        {errors.token && <p className="text-xs text-kiln-danger">{errors.token}</p>}
                                    </>
                                )}
                            </Form>
                            {mirror && (
                                <div className="mt-2 flex flex-wrap gap-2">
                                    {mirror.enabled ? (
                                        <ConfirmForm
                                            action={`/repositories/${repository.id}/mirrors`}
                                            method="delete"
                                            title="Disable the mirror?"
                                            body="Stops syncing to the remote. The mirror's settings and stored token stay, so you can enable it again — disabling is reversible."
                                            confirmLabel="disable mirror"
                                            label="disable mirror"
                                            variant="ghost"
                                            buttonClassName="px-3 py-1.5 text-xs"
                                        />
                                    ) : (
                                        <Form action={`/repositories/${repository.id}/mirrors/enable`} method="post">
                                            {({ processing }) => (
                                                <Button
                                                    type="submit"
                                                    variant="secondary"
                                                    processing={processing}
                                                    className="px-3 py-1.5 text-xs"
                                                >
                                                    enable mirror
                                                </Button>
                                            )}
                                        </Form>
                                    )}
                                </div>
                            )}
                        </section>

                        <section className="mb-8">
                            <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">danger zone</h3>

                            <div className="mt-3">
                                {repository.archived ? (
                                    <Form action={`/repositories/${repository.id}/unarchive`} method="post">
                                        {({ processing }) => (
                                            <Button
                                                type="submit"
                                                variant="secondary"
                                                processing={processing}
                                                className="px-3 py-1.5 text-xs"
                                            >
                                                unarchive repository
                                            </Button>
                                        )}
                                    </Form>
                                ) : (
                                    <Form action={`/repositories/${repository.id}/archive`} method="post">
                                        {({ processing }) => (
                                            <Button
                                                type="submit"
                                                variant="secondary"
                                                processing={processing}
                                                className="px-3 py-1.5 text-xs"
                                            >
                                                archive repository
                                            </Button>
                                        )}
                                    </Form>
                                )}
                                <p className="mt-1 font-mono text-[10px] text-kiln-muted">
                                    archived repositories are read-only: no change requests, runs, agent dispatch,
                                    comments, or pushes.
                                </p>
                            </div>

                            <Form
                                action={`/repositories/${repository.id}/transfer`}
                                method="post"
                                className="mt-4 flex flex-wrap items-end gap-2"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <label className="flex-1">
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                transfer ownership to (admin or write member)
                                            </span>
                                            <select
                                                name="user_id"
                                                className="mt-1 w-full rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                                disabled={!isOwner}
                                            >
                                                {members
                                                    .filter(
                                                        (member) => member.role === 'admin' || member.role === 'write',
                                                    )
                                                    .map((member) => (
                                                        <option key={member.user_id} value={member.user_id}>
                                                            {member.user.name} ({member.role})
                                                        </option>
                                                    ))}
                                            </select>
                                        </label>
                                        <Button
                                            type="submit"
                                            variant="secondary"
                                            processing={processing}
                                            disabled={!isOwner}
                                            className="px-3 py-1.5 text-xs"
                                        >
                                            transfer
                                        </Button>
                                        {errors.user_id && (
                                            <p className="w-full text-xs text-kiln-danger">{errors.user_id}</p>
                                        )}
                                    </>
                                )}
                            </Form>

                            {!isOwner && (
                                <Form action={`/repositories/${repository.id}/leave`} method="post" className="mt-4">
                                    {({ processing }) => (
                                        <Button
                                            type="submit"
                                            variant="ghost"
                                            processing={processing}
                                            className="px-3 py-1.5 text-xs"
                                        >
                                            leave repository
                                        </Button>
                                    )}
                                </Form>
                            )}

                            <ConfirmForm
                                action={`/repositories/${repository.id}/delete`}
                                method="post"
                                title={`Delete ${repository.name}?`}
                                body="Deleting removes the repository, its storage, and all of its records. Runs still active block the deletion. This cannot be undone."
                                confirmLabel="delete repository"
                                label="delete repository"
                                variant="danger"
                                disabled={confirmDelete !== repository.name}
                                buttonClassName="px-3 py-1.5 text-xs"
                                className="mt-4 flex flex-wrap items-end gap-2"
                            >
                                {({ errors }) => (
                                    <>
                                        <label className="flex-1">
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                type {repository.name} to delete
                                            </span>
                                            <input
                                                name="confirm"
                                                value={confirmDelete}
                                                onChange={(event) => setConfirmDelete(event.target.value)}
                                                className="mt-1 w-full rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                            />
                                        </label>
                                        {errors.confirm && (
                                            <p className="w-full text-xs text-kiln-danger">{errors.confirm}</p>
                                        )}
                                    </>
                                )}
                            </ConfirmForm>
                            <p className="mt-1 font-mono text-[10px] text-kiln-muted">
                                deleting removes the repository, its storage, and all of its records. Runs still active
                                block the deletion.
                            </p>
                        </section>
                    </>
                )}
            </section>
        </div>
    );
}

/// A last-updated stamp in the reader's locale; the raw prop value is the
/// fallback so the stamp always renders.
function formatStamp(value: string): string {
    const date = new Date(value);
    return Number.isNaN(date.getTime()) ? value : date.toLocaleString();
}

/// The deploy-target manager (D9): each environment lists its variable names
/// with a masked/plain indicator and a last-updated stamp — never a value —
/// and every key is managed one action at a time through the per-key
/// endpoints. Values are write-only: a value input is never pre-filled and
/// no stored value is ever rendered back.
function DeployTargets({ repositoryId, environments }: { repositoryId: number; environments: Environment[] }) {
    return (
        <>
            {environments.map((environment) => (
                <div key={environment.id} className="mt-3 rounded-lg border border-kiln-border p-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <span className="min-w-0 break-words font-mono text-sm text-kiln-text">{environment.name}</span>
                        <ConfirmForm
                            action={`/repositories/${repositoryId}/environments`}
                            method="delete"
                            title={`Retire ${environment.name}?`}
                            body="Removes the deploy target and its stored variables from the repository. Deploys that already cite it stay on the record. This cannot be undone."
                            confirmLabel="retire target"
                            label="retire"
                            variant="ghost"
                            buttonClassName="font-mono text-xs text-kiln-muted hover:text-kiln-danger"
                        >
                            <input type="hidden" name="name" value={environment.name} />
                        </ConfirmForm>
                    </div>
                    {environment.keys.length === 0 ? (
                        <p className="mt-2 font-mono text-[10px] text-kiln-muted">
                            no keys yet — add one below; stored values never come back to this page.
                        </p>
                    ) : (
                        <ul className="mt-2 space-y-1">
                            {environment.keys.map((key) => (
                                <li
                                    key={key.name}
                                    className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-md border border-kiln-border px-2 py-1.5"
                                >
                                    <span className="break-all font-mono text-xs text-kiln-text">{key.name}</span>
                                    <span
                                        className={`rounded px-1.5 py-0.5 font-mono text-[10px] ${
                                            key.masked
                                                ? 'bg-kiln-surface2 text-ember-bright'
                                                : 'bg-kiln-surface2 text-kiln-muted'
                                        }`}
                                    >
                                        {key.masked ? 'masked' : 'plain'}
                                    </span>
                                    <span className="font-mono text-[10px] text-kiln-muted">
                                        updated {formatStamp(key.updated_at)}
                                    </span>
                                    <div className="ml-auto flex flex-wrap items-center gap-2">
                                        <Form
                                            action={`/repositories/${repositoryId}/environments/key/set`}
                                            method="post"
                                            className="flex flex-wrap items-center gap-2"
                                        >
                                            {({ processing, errors }) => (
                                                <>
                                                    <input type="hidden" name="name" value={environment.name} />
                                                    <input type="hidden" name="key" value={key.name} />
                                                    <input
                                                        type="password"
                                                        name="value"
                                                        autoComplete="new-password"
                                                        placeholder="value (write-only)"
                                                        className="w-44 rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                                    />
                                                    <Button
                                                        type="submit"
                                                        variant="ghost"
                                                        processing={processing}
                                                        className="px-2 py-1 text-[10px]"
                                                    >
                                                        {key.masked ? 'rotate' : 'edit'}
                                                    </Button>
                                                    {errors.value && (
                                                        <p className="w-full text-xs text-kiln-danger">
                                                            {errors.value}
                                                        </p>
                                                    )}
                                                </>
                                            )}
                                        </Form>
                                        <ConfirmForm
                                            action={`/repositories/${repositoryId}/environments/key/delete`}
                                            method="post"
                                            title={`Delete key ${key.name}?`}
                                            body={`Removes only ${key.name} from ${environment.name}; every other key stays exactly as it is. This cannot be undone.`}
                                            confirmLabel="delete key"
                                            label="delete"
                                            variant="ghost"
                                            buttonClassName="px-2 py-1 font-mono text-[10px] text-kiln-muted hover:text-kiln-danger"
                                        >
                                            <input type="hidden" name="name" value={environment.name} />
                                            <input type="hidden" name="key" value={key.name} />
                                        </ConfirmForm>
                                    </div>
                                </li>
                            ))}
                        </ul>
                    )}
                    <Form
                        action={`/repositories/${repositoryId}/environments/key/add`}
                        method="post"
                        className="mt-2 flex flex-wrap items-end gap-2"
                    >
                        {({ processing, errors }) => (
                            <>
                                <input type="hidden" name="name" value={environment.name} />
                                <FormField
                                    name="key"
                                    label="key"
                                    placeholder="NEW_KEY"
                                    className="[&_input]:font-mono [&_input]:text-xs"
                                />
                                <label>
                                    <span className="font-mono text-[10px] text-kiln-muted">value (write-only)</span>
                                    <input
                                        type="password"
                                        name="value"
                                        autoComplete="new-password"
                                        placeholder="never shown on this page"
                                        className="mt-1 w-44 rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs"
                                    />
                                </label>
                                <Button
                                    type="submit"
                                    variant="secondary"
                                    processing={processing}
                                    className="px-3 py-1.5 text-xs"
                                >
                                    add key
                                </Button>
                                {errors.key && <p className="w-full text-xs text-kiln-danger">{errors.key}</p>}
                                {errors.value && <p className="w-full text-xs text-kiln-danger">{errors.value}</p>}
                            </>
                        )}
                    </Form>
                </div>
            ))}
            <Form
                action={`/repositories/${repositoryId}/environments`}
                method="post"
                className="mt-4 flex flex-wrap gap-2"
            >
                {({ processing }) => (
                    <>
                        <FormField
                            name="name"
                            label="Environment name"
                            placeholder="environment — e.g. production"
                            className="[&_input]:font-mono"
                        />
                        <Button type="submit" variant="secondary" processing={processing} className="px-3 py-2 text-xs">
                            add target
                        </Button>
                    </>
                )}
            </Form>
        </>
    );
}

/// The one-click sample action as a form POST: the server seeds the sample
/// repository, starts its run and redirects to the run page.
function SampleActionButton({ action }: { action: SampleAction }) {
    return (
        <Form action={action.href} method="post">
            <Button type="submit" variant="secondary" className="px-3 py-1.5 text-xs">
                {action.label}
            </Button>
        </Form>
    );
}
