import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/button';
import { EmptyState } from '../../components/empty_state';
import { StatusBadge } from '../../components/status_badge';
import { WorkflowRunForm } from '../../components/workflow_run_form';
import type { RunFormBranch, WorkflowInput } from '../../components/workflow_run_form';

type WorkflowCard = {
    path: string;
    name: string | null;
    triggers: string[];
    manual: boolean;
    inputs: WorkflowInput[];
    error: string | null;
};

type TriggerDetail = { trigger: string; branches: string[] | null; cron: string | null };

type StepDetail = {
    name?: string | null;
    run?: string | null;
    uses?: string | null;
    with?: Record<string, unknown>;
    required?: boolean;
};

type JobDetail = {
    name?: string | null;
    needs?: string[];
    environment?: string | null;
    environment_vars?: string | null;
    outputs?: Record<string, string>;
    artifacts?: string[];
    timeout_minutes?: number | null;
    steps?: StepDetail[];
};

type DefinitionSummary = {
    name: string | null;
    path: string;
    triggers: TriggerDetail[];
    manual: boolean;
    inputs: WorkflowInput[];
    jobs: Record<string, JobDetail>;
    concurrency: string | null;
    review: { approvals: number | null; agent: boolean | null } | null;
};

type RunRow = {
    id: number;
    sha: string;
    branch: string;
    trigger: string;
    status: string;
    created_at: string;
};

type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
    links: { url: string | null; label: string; page: number | null; active: boolean }[];
};

type Props = {
    repository: { id: number; name: string };
    path: string;
    workflow: WorkflowCard;
    definition: DefinitionSummary | null;
    parse_error: string | null;
    paused: { paused_at: string; paused_by: { id: number; name: string } | null } | null;
    can_write: boolean;
    last_run: { id: number; status: string; trigger: string; created_at: string } | null;
    runs: Paginator<RunRow>;
    branches: RunFormBranch[];
    default_branch: string;
};

/// The workflow's home page: its parsed definition (or the loud parse
/// error), its latest run, its own runs, and — for manual workflows — the
/// Run form. Writers get the pause/resume control; the paused state shows as
/// a badge here and on the repository's Workflows tab.
export default function Show({
    repository,
    path,
    workflow,
    definition,
    parse_error,
    paused,
    can_write,
    last_run,
    runs,
    branches,
    default_branch,
}: Props) {
    const title = workflow.name ?? path;

    return (
        <div className="mx-auto max-w-3xl">
            <Link
                href={`/repositories/${repository.id}?tab=workflows`}
                className="font-mono text-xs text-kiln-muted hover:text-kiln-text"
            >
                ← {repository.name} · workflows
            </Link>

            <div className="mt-2 flex flex-wrap items-center gap-2">
                <h1 className="break-all font-mono text-2xl text-ember-bright">{title}</h1>
                {paused && (
                    <span className="rounded border border-kiln-border-bright bg-kiln-surface2 px-2 py-0.5 font-mono text-xs text-kiln-dim">
                        paused
                    </span>
                )}
                {can_write && !workflow.error && (
                    <Link
                        href={`/repositories/${repository.id}/workflows/edit/${path}`}
                        className="ml-auto rounded-md border border-kiln-border-bright bg-kiln-surface px-2 py-0.5 font-mono text-xs text-kiln-dim hover:border-ember hover:text-ember-bright"
                    >
                        edit
                    </Link>
                )}
            </div>
            <p className="mt-1 break-all font-mono text-xs text-kiln-muted">{path}</p>

            {paused && (
                <p className="mt-3 rounded-md border border-kiln-border-bright bg-kiln-surface2 px-3 py-2 font-mono text-xs text-kiln-dim">
                    paused{paused.paused_by ? ` by ${paused.paused_by.name}` : ''} — push, change request, and schedule
                    firings skip this workflow, and manual runs are refused until it is resumed.
                </p>
            )}

            {can_write && (
                <div className="mt-3">
                    {paused ? (
                        <Form action={`/repositories/${repository.id}/workflows/resume`} method="post">
                            {({ processing }) => (
                                <>
                                    <input type="hidden" name="path" value={path} />
                                    <Button
                                        type="submit"
                                        variant="secondary"
                                        processing={processing}
                                        className="px-3 py-1.5 text-xs"
                                    >
                                        resume
                                    </Button>
                                </>
                            )}
                        </Form>
                    ) : (
                        <Form action={`/repositories/${repository.id}/workflows/pause`} method="post">
                            {({ processing }) => (
                                <>
                                    <input type="hidden" name="path" value={path} />
                                    <Button
                                        type="submit"
                                        variant="secondary"
                                        processing={processing}
                                        className="px-3 py-1.5 text-xs"
                                    >
                                        pause
                                    </Button>
                                </>
                            )}
                        </Form>
                    )}
                </div>
            )}

            {parse_error && (
                <p className="mt-4 rounded-md border border-kiln-danger/60 bg-kiln-surface px-3 py-2 font-mono text-xs break-all text-kiln-danger">
                    {parse_error}
                </p>
            )}

            <section className="mt-6">
                <h2 className="font-mono text-sm text-kiln-dim">definition</h2>
                {definition ? (
                    <div className="mt-2 space-y-3 rounded-lg border border-kiln-border p-3 text-sm">
                        <div className="flex flex-wrap gap-1">
                            {definition.triggers.map((trigger) => (
                                <span
                                    key={trigger.trigger}
                                    className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim"
                                    title={
                                        [
                                            trigger.cron ? `cron ${trigger.cron}` : null,
                                            trigger.branches ? `branches: ${trigger.branches.join(', ')}` : null,
                                        ]
                                            .filter(Boolean)
                                            .join(' · ') || undefined
                                    }
                                >
                                    {trigger.trigger}
                                    {trigger.cron ? ` ${trigger.cron}` : ''}
                                </span>
                            ))}
                            {definition.manual && (
                                <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim">
                                    manual
                                </span>
                            )}
                        </div>
                        {definition.concurrency && (
                            <p className="font-mono text-xs text-kiln-muted">concurrency: {definition.concurrency}</p>
                        )}
                        {definition.review && (
                            <p className="font-mono text-xs text-kiln-muted">
                                review: {definition.review.approvals ?? '—'} approvals
                                {definition.review.agent ? ' (agent counts)' : ''}
                            </p>
                        )}
                        {definition.inputs.length > 0 && (
                            <div>
                                <h3 className="font-mono text-xs text-kiln-muted">inputs</h3>
                                <ul className="mt-1 space-y-1">
                                    {definition.inputs.map((input) => (
                                        <li key={input.name} className="font-mono text-xs text-kiln-dim">
                                            {input.name}: {input.type}
                                            {input.required ? ' (required)' : ''}
                                            {input.choices ? ` [${input.choices.join(' | ')}]` : ''}
                                        </li>
                                    ))}
                                </ul>
                            </div>
                        )}
                        <div>
                            <h3 className="font-mono text-xs text-kiln-muted">jobs</h3>
                            {Object.keys(definition.jobs).length === 0 ? (
                                <p className="mt-1 font-mono text-xs text-kiln-muted">no jobs</p>
                            ) : (
                                <ul className="mt-1 space-y-2">
                                    {Object.entries(definition.jobs).map(([key, job]) => (
                                        <li
                                            key={key}
                                            className="rounded-md border border-kiln-border bg-kiln-surface px-2 py-1.5"
                                        >
                                            <p className="font-mono text-xs text-kiln-text">
                                                {job.name ?? key}
                                                {job.environment && (
                                                    <span className="ml-2 text-kiln-dim">
                                                        environment: {job.environment}
                                                    </span>
                                                )}
                                                {job.environment_vars && (
                                                    <span className="ml-2 text-kiln-dim">
                                                        vars: {job.environment_vars}
                                                    </span>
                                                )}
                                            </p>
                                            {job.needs && job.needs.length > 0 && (
                                                <p className="mt-0.5 font-mono text-xs text-kiln-muted">
                                                    needs: {job.needs.join(', ')}
                                                </p>
                                            )}
                                            <ul className="mt-1 space-y-0.5">
                                                {(job.steps ?? []).map((step, index) => (
                                                    <li
                                                        key={index}
                                                        className="break-all font-mono text-xs text-kiln-dim"
                                                    >
                                                        {step.run
                                                            ? `run: ${step.run}`
                                                            : `uses: ${step.uses ?? ''}${
                                                                  step.with && Object.keys(step.with).length > 0
                                                                      ? ` ${JSON.stringify(step.with)}`
                                                                      : ''
                                                              }`}
                                                        {step.required ? ' (required)' : ''}
                                                    </li>
                                                ))}
                                            </ul>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </div>
                    </div>
                ) : (
                    <p className="mt-2 font-mono text-xs text-kiln-muted">
                        the file doesn't parse — the error above names it.
                    </p>
                )}
            </section>

            <section className="mt-6">
                <h2 className="font-mono text-sm text-kiln-dim">latest run</h2>
                {last_run ? (
                    <div className="mt-2 flex flex-wrap items-center gap-3 text-sm">
                        <Link
                            href={`/builds/${last_run.id}`}
                            className="shrink-0 font-mono text-ember-bright hover:underline"
                        >
                            run #{last_run.id}
                        </Link>
                        {last_run.trigger !== 'push' && (
                            <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim">
                                {last_run.trigger}
                            </span>
                        )}
                        <StatusBadge status={last_run.status} />
                    </div>
                ) : (
                    <p className="mt-2 font-mono text-xs text-kiln-muted">no runs yet</p>
                )}
            </section>

            <section className="mt-6">
                <h2 className="font-mono text-sm text-kiln-dim">runs</h2>
                {runs.data.length === 0 ? (
                    <div className="mt-2">
                        <EmptyState hint="No runs of this workflow yet — a push, change request, schedule, or manual run creates one." />
                    </div>
                ) : (
                    <ul className="mt-2 space-y-1">
                        {runs.data.map((run) => (
                            <li key={run.id} className="flex flex-wrap items-center gap-3 text-sm">
                                <Link
                                    href={`/builds/${run.id}`}
                                    className="shrink-0 font-mono text-ember-bright hover:underline"
                                >
                                    run #{run.id}
                                </Link>
                                {run.trigger !== 'push' && (
                                    <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim">
                                        {run.trigger}
                                    </span>
                                )}
                                <span className="break-all font-mono text-xs text-kiln-muted">{run.branch}</span>
                                <span className="font-mono text-xs text-kiln-muted">{run.sha.slice(0, 7)}</span>
                                <StatusBadge status={run.status} />
                            </li>
                        ))}
                    </ul>
                )}
                {runs.last_page > 1 && (
                    <nav className="mt-4 flex flex-wrap items-center gap-1" aria-label="run pages">
                        {runs.links.map((link, index) =>
                            link.url === null ? (
                                <span key={index} className="px-2 py-1 font-mono text-xs text-kiln-muted">
                                    {link.label}
                                </span>
                            ) : (
                                <Link
                                    key={index}
                                    href={link.url}
                                    className={`px-2 py-1 font-mono text-xs ${
                                        link.active
                                            ? 'border-b-2 border-ember text-ember-bright'
                                            : 'text-kiln-muted hover:text-kiln-text'
                                    }`}
                                >
                                    {link.label}
                                </Link>
                            ),
                        )}
                    </nav>
                )}
            </section>

            {workflow.manual && !workflow.error && (
                <section className="mt-6">
                    <h2 className="font-mono text-sm text-kiln-dim">run by hand</h2>
                    <div className="mt-2">
                        <WorkflowRunForm
                            repositoryId={repository.id}
                            workflow={workflow}
                            branches={branches}
                            defaultBranch={default_branch}
                            disabled={paused !== null}
                            disabledReason={
                                paused !== null
                                    ? 'this workflow is paused — resume it above to run it by hand'
                                    : undefined
                            }
                        />
                    </div>
                </section>
            )}
        </div>
    );
}
