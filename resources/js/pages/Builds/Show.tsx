import { useEcho } from '@laravel/echo-react';
import { Form, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Alert } from '../../components/alert';
import { Button } from '../../components/button';
import { Card } from '../../components/card';
import { Cone, ConeState } from '../../components/cone';
import { ConfirmDialog } from '../../components/confirm_dialog';
import { FormField } from '../../components/form_field';
import { HeatDial } from '../../components/heat_dial';
import { kindLabel } from '../../components/kind_labels';
import { SampleChecklist } from '../../components/sample_checklist';
import { ScrollX } from '../../components/scroll_x';
import { StatusBadge } from '../../components/status_badge';

type Step = {
    id: number;
    name: string;
    status: string;
    output: string | null;
    started_at: string | null;
    finished_at: string | null;
};

type Build = {
    id: number;
    branch: string;
    sha: string;
    status: string;
    trigger: string;
    workflow_path: string | null;
    workflow_name: string | null;
    inputs: Record<string, unknown> | null;
    repository: { id: number; name: string };
    steps: Step[];
};

type LogAppended = {
    step: string;
    text: string;
};

const statusColor = (status: string) =>
    status === 'succeeded'
        ? 'text-kiln-success'
        : status === 'failed'
          ? 'text-kiln-danger'
          : status === 'running'
            ? 'text-ember-bright'
            : 'text-kiln-muted';

type JourneyEvent = {
    id: number;
    kind: string;
    summary: string;
    created_at: string;
    actor?: { name: string } | null;
};

type Session = {
    id: number;
    prompt: string;
    status: string;
    input_tokens: number;
    output_tokens: number;
    change_request?: { id: number; number: number; title: string } | null;
};

type BuildOutput = {
    id: number;
    job: string;
    name: string;
    value: string;
};

type BuildArtifact = {
    id: number;
    job: string;
    path: string;
    size: number;
};

type DeployApprovalItem = {
    id: number;
    job: string;
    role: string | null;
    decision: string;
    decided_at: string | null;
    approver: { name: string } | null;
};

function fileSize(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

type SampleContext = {
    id: number;
    name: string;
    link: string;
    repository_id: number;
    change_request_id: number | null;
};

type Props = {
    build?: Build | null;
    sessions: Session[];
    outputs?: BuildOutput[] | null;
    artifacts?: BuildArtifact[] | null;
    pending_deploy_jobs: string[];
    deploy_approvals: DeployApprovalItem[];
    fixable_change_request_id: number | null;
    can_write: boolean;
    journey: JourneyEvent[];
    is_sample: boolean;
    sample: SampleContext | null;
};

type JobGroup = {
    name: string;
    steps: Step[];
};

function stepPlacement(name: string): { job: string; label: string } {
    const slash = name.indexOf(' / ');

    if (slash >= 0) {
        return { job: name.slice(0, slash), label: name.slice(slash + 3) };
    }

    for (const prefix of ['gate ', 'job ', 'record ']) {
        if (name.startsWith(prefix)) {
            return { job: name.slice(prefix.length), label: prefix.trim() };
        }
    }

    return { job: 'setup', label: name };
}

function groupSteps(steps: Step[]): JobGroup[] {
    const groups = new Map<string, Step[]>();

    for (const step of steps) {
        const { job } = stepPlacement(step.name);
        groups.set(job, [...(groups.get(job) ?? []), step]);
    }

    return [...groups.entries()].map(([name, grouped]) => ({ name, steps: grouped }));
}

function groupStatus(steps: Step[]): string {
    if (steps.some((step) => step.status === 'failed')) return 'failed';
    if (steps.some((step) => step.status === 'running')) return 'running';
    if (steps.every((step) => step.status === 'succeeded')) return 'succeeded';
    return 'pending';
}

function duration(step: Step): string {
    if (!step.started_at || !step.finished_at) return '';
    const seconds = Math.round((new Date(step.finished_at).getTime() - new Date(step.started_at).getTime()) / 1000);
    return `${seconds}s`;
}

export default function Show({
    build,
    sessions,
    outputs,
    artifacts,
    pending_deploy_jobs,
    deploy_approvals,
    fixable_change_request_id,
    can_write,
    journey,
    is_sample,
    sample,
}: Props) {
    const [tail, setTail] = useState<Record<string, string>>({});
    const [confirmCancel, setConfirmCancel] = useState(false);
    const buildId = build?.id ?? 0;

    // The build prop refreshes through the live prop on every step change, and
    // the server has already stored every log line, so the streamed tail only
    // needs to cover the gap until the next refresh.
    useEffect(() => {
        setTail({});
    }, [build]);

    useEcho<LogAppended>(`builds.${buildId}`, '.log.appended', (event) => {
        setTail((current) => ({
            ...current,
            [event.step]: (current[event.step] ?? '') + event.text,
        }));
    });

    if (!build) {
        return (
            <div className="mx-auto max-w-4xl">
                <p className="font-mono text-xs text-kiln-muted">loading the run…</p>
            </div>
        );
    }

    return (
        <div className="mx-auto max-w-4xl">
            <div className="flex flex-wrap items-start justify-between gap-4">
                <div className="min-w-0">
                    <h1 className="break-words font-mono text-xl text-ember-bright">
                        <Link href={`/repositories/${build.repository.id}`} className="hover:underline">
                            {build.repository.name}
                        </Link>{' '}
                        · run #{build.id}
                        {build.workflow_name && (
                            <span className="ml-2 text-sm text-kiln-dim">{build.workflow_name}</span>
                        )}
                    </h1>
                    {fixable_change_request_id && (
                        <p className="mt-1 font-mono text-xs">
                            <Link
                                href={`/change-requests/${fixable_change_request_id}`}
                                className="text-ember-bright hover:underline"
                            >
                                change request #{fixable_change_request_id}
                            </Link>{' '}
                            <span className="text-kiln-muted">this run was fired on its branch</span>
                        </p>
                    )}
                    <p className="mt-1 break-all font-mono text-xs text-kiln-muted">
                        {build.branch} @ {build.sha.slice(0, 7)}
                        {build.trigger !== 'push' && <span className="ml-2 text-kiln-dim">{build.trigger}</span>}
                    </p>
                    {build.inputs && Object.keys(build.inputs).length > 0 && (
                        <div className="mt-2 flex flex-wrap gap-2">
                            {Object.entries(build.inputs).map(([name, value]) => (
                                <span
                                    key={name}
                                    className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-kiln-dim"
                                >
                                    {name}: {String(value)}
                                </span>
                            ))}
                        </div>
                    )}
                </div>
                <div className="flex shrink-0 items-start gap-3">
                    <Link
                        href={`/repositories/${build.repository.id}/history`}
                        className="font-mono text-xs text-kiln-muted hover:text-ember-bright"
                    >
                        history
                    </Link>
                    {/* one status instrument, not two: the dial while the firing
                        runs, the cone once it has settled */}
                    {build.status === 'running' || build.status === 'queued' ? (
                        <HeatDial
                            passed={build.steps.filter((step) => step.status === 'succeeded').length}
                            total={build.steps.length}
                            status={build.status === 'queued' ? 'pending' : 'running'}
                            label={`run #${build.id}: ${build.status}`}
                        />
                    ) : (
                        <Cone
                            state={build.status as ConeState}
                            label={`run #${build.id}: ${build.status}`}
                            className="h-10 w-10"
                        />
                    )}
                    <StatusBadge status={build.status} />
                </div>
            </div>

            {build.workflow_path && (
                <p className="mt-3 break-all font-mono text-xs text-kiln-muted">{build.workflow_path}</p>
            )}

            {is_sample && sample && (
                <div className="mt-6">
                    <SampleChecklist repositoryId={sample.repository_id} changeRequestId={sample.change_request_id} />
                </div>
            )}

            <div className="mt-8 space-y-6">
                {groupSteps(build.steps).map((group) => {
                    const status = groupStatus(group.steps);

                    return (
                        <section key={group.name} className="relative border-l border-kiln-border pl-6">
                            <span
                                className={`absolute -left-[5px] top-2 h-2.5 w-2.5 rounded-full ${
                                    status === 'failed'
                                        ? 'bg-kiln-danger'
                                        : status === 'running'
                                          ? 'bg-ember-bright'
                                          : status === 'succeeded'
                                            ? 'bg-kiln-success'
                                            : 'bg-kiln-border-bright'
                                }`}
                            />
                            <header className="flex flex-wrap items-center justify-between gap-2">
                                <h2 className="min-w-0 break-all font-mono text-sm text-ember-bright">{group.name}</h2>
                                <span className="flex items-center gap-2 font-mono text-xs">
                                    <span className="text-kiln-muted">
                                        {group.steps.filter((step) => step.status === 'succeeded').length}/
                                        {group.steps.length} steps
                                    </span>
                                    <span className={statusColor(status)}>{status}</span>
                                </span>
                            </header>

                            <div className="mt-3 space-y-2">
                                {group.steps.map((step) => (
                                    <section
                                        key={step.id}
                                        className="overflow-hidden rounded-lg border border-kiln-border bg-kiln-surface/60"
                                    >
                                        <header className="flex flex-wrap items-center justify-between gap-2 border-b border-kiln-border px-4 py-2">
                                            <span className="flex min-w-0 items-center gap-2 font-mono text-xs text-kiln-dim">
                                                <Cone
                                                    state={step.status as ConeState}
                                                    label={`step ${step.name}: ${step.status}`}
                                                />
                                                {stepPlacement(step.name).label}
                                            </span>
                                            <span className="flex items-center gap-2 font-mono text-xs">
                                                {duration(step) && (
                                                    <span className="text-kiln-muted">{duration(step)}</span>
                                                )}
                                                <span className={statusColor(step.status)}>{step.status}</span>
                                            </span>
                                        </header>
                                        <ScrollX>
                                            <pre className="max-h-96 overflow-auto px-4 py-3 font-mono text-xs whitespace-pre-wrap text-kiln-dim">
                                                {(step.output ?? '') + (tail[step.name] ?? '') || 'no output yet'}
                                            </pre>
                                        </ScrollX>
                                    </section>
                                ))}
                            </div>
                        </section>
                    );
                })}

                {(outputs?.length ?? 0) > 0 && (
                    <Card className="mt-8" title="job outputs">
                        <ul className="space-y-1">
                            {outputs?.map((output) => (
                                <li key={output.id} className="flex flex-wrap items-baseline gap-2 text-sm">
                                    <span className="break-all font-mono text-xs text-kiln-muted">
                                        {output.job} / {output.name}
                                    </span>
                                    <span className="min-w-0 break-all font-mono text-xs text-kiln-text">
                                        {output.value}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    </Card>
                )}

                {(artifacts?.length ?? 0) > 0 && (
                    <Card className="mt-8" title="artifacts">
                        <ul className="space-y-1">
                            {artifacts?.map((artifact) => (
                                <li key={artifact.id} className="flex flex-wrap items-baseline gap-3 text-sm">
                                    <a
                                        href={`/builds/${build.id}/artifacts/${artifact.id}`}
                                        className="break-all font-mono text-xs text-ember-bright hover:underline"
                                    >
                                        {artifact.path}
                                    </a>
                                    <span className="font-mono text-xs text-kiln-muted">{artifact.job}</span>
                                    <span className="font-mono text-xs text-kiln-muted">{fileSize(artifact.size)}</span>
                                </li>
                            ))}
                        </ul>
                    </Card>
                )}

                {sessions.length > 0 && (
                    <Card className="mt-8" title="the sessions this run spawned">
                        <ul className="space-y-2">
                            {sessions.map((session) => (
                                <li key={session.id} className="flex flex-wrap items-center gap-3 text-sm">
                                    <Link
                                        href={`/agent-runs/${session.id}`}
                                        className="shrink-0 font-mono text-ember-bright hover:underline"
                                    >
                                        session #{session.id}
                                    </Link>
                                    <span className="min-w-0 truncate font-mono text-xs text-kiln-muted">
                                        {session.prompt}
                                    </span>
                                    <span className="font-mono text-xs text-kiln-muted">
                                        {session.input_tokens + session.output_tokens} tokens
                                    </span>
                                    <StatusBadge status={session.status} />
                                    {session.change_request && (
                                        <Link
                                            href={`/change-requests/${session.change_request.id}`}
                                            className="font-mono text-xs text-ember-bright hover:underline"
                                        >
                                            → change request #{session.change_request.number}
                                        </Link>
                                    )}
                                </li>
                            ))}
                        </ul>
                    </Card>
                )}

                {can_write && (build.status === 'queued' || build.status === 'running') && (
                    <Card title="cancel this run">
                        <p className="mb-3 text-xs text-kiln-dim">
                            Stops the workflow and marks pending and running steps cancelled.
                        </p>
                        <Form action={`/builds/${build.id}/cancels`} method="post">
                            {({ processing }) => (
                                <Button
                                    type="button"
                                    variant="danger"
                                    disabled={processing}
                                    onClick={() => setConfirmCancel(true)}
                                >
                                    cancel run
                                </Button>
                            )}
                        </Form>
                        <ConfirmDialog
                            open={confirmCancel}
                            title="Cancel this run?"
                            body="Stops the workflow and marks pending and running steps cancelled. The run stays on the record."
                            confirmLabel="cancel run"
                            cancelLabel="keep it running"
                            danger
                            onConfirm={() => {
                                setConfirmCancel(false);
                                document
                                    .querySelector<HTMLFormElement>(`form[action="/builds/${build.id}/cancels"]`)
                                    ?.requestSubmit();
                            }}
                            onCancel={() => setConfirmCancel(false)}
                        />
                    </Card>
                )}

                {can_write && (build.status === 'failed' || build.status === 'succeeded') && (
                    <Card title="run it again">
                        <p className="mb-3 text-xs text-kiln-dim">
                            The same commit, the same trigger
                            {build.inputs && Object.keys(build.inputs).length > 0 && ', the same inputs'} — a new run,
                            the old one stays on the record.
                        </p>
                        <Form action={`/builds/${build.id}/re-runs`} method="post">
                            {({ processing }) => (
                                <Button type="submit" variant="secondary" processing={processing}>
                                    re-run
                                </Button>
                            )}
                        </Form>
                    </Card>
                )}

                {fixable_change_request_id && (
                    <Card>
                        <Alert tone="warning" title="let the kiln heal this" className="mb-3">
                            An agent gets the failing logs and works in the change request's worktree — its fix commits
                            and re-fires the checks.
                        </Alert>
                        <Form action={`/builds/${build.id}/agent-fix`} method="post">
                            {({ processing }) => (
                                <Button type="submit" processing={processing}>
                                    send the logs to an agent
                                </Button>
                            )}
                        </Form>
                    </Card>
                )}

                <Card className="mt-8" title="Dispatch an agent">
                    <Form action={`/builds/${build.id}/agent-runs`} method="post" className="space-y-2">
                        {({ processing }) => (
                            <>
                                <FormField
                                    as="textarea"
                                    name="prompt"
                                    label="Prompt"
                                    rows={2}
                                    placeholder="What should the agent look at?"
                                />
                                <Button type="submit" processing={processing}>
                                    Dispatch
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
            {pending_deploy_jobs.length > 0 && (
                <section className="mt-8">
                    <Alert tone="warning" title="awaiting a person's decision" />
                    {pending_deploy_jobs.map((job) => {
                        const gate = deploy_approvals.find(
                            (approval) => approval.job === job && approval.decision === 'pending',
                        );

                        return (
                            <div key={job} className="mt-3">
                                <p className="break-all font-mono text-sm text-kiln-text">
                                    {job}
                                    {gate?.role && (
                                        <span className="ml-2 font-mono text-xs text-kiln-muted">
                                            gate asks for role {gate.role}
                                        </span>
                                    )}
                                </p>
                                {can_write && (
                                    <div className="mt-2 flex flex-wrap items-end gap-2">
                                        <Form
                                            action={`/builds/${build.id}/deploy-approvals`}
                                            method="post"
                                            className="flex items-end gap-2"
                                        >
                                            <input type="hidden" name="job" value={job} />
                                            <input type="hidden" name="decision" value="approved" />
                                            <Button
                                                type="submit"
                                                className="bg-kiln-success px-3 py-1.5 text-xs hover:bg-kiln-success/80"
                                            >
                                                Approve
                                            </Button>
                                        </Form>
                                        <Form
                                            action={`/builds/${build.id}/deploy-approvals`}
                                            method="post"
                                            className="flex items-end gap-2"
                                        >
                                            <input type="hidden" name="job" value={job} />
                                            <input type="hidden" name="decision" value="rejected" />
                                            <FormField
                                                name="reason"
                                                label="Reason"
                                                placeholder="why (recorded on the run)"
                                                className="w-64 max-w-full min-w-0"
                                            />
                                            <Button type="submit" variant="danger" className="px-3 py-1.5 text-xs">
                                                Reject
                                            </Button>
                                        </Form>
                                    </div>
                                )}
                            </div>
                        );
                    })}
                </section>
            )}

            {deploy_approvals.some((approval) => approval.decision !== 'pending') && (
                <Card className="mt-8" title="deploy gate decisions">
                    <ul className="space-y-2">
                        {deploy_approvals
                            .filter((approval) => approval.decision !== 'pending')
                            .map((approval) => (
                                <li key={approval.id} className="flex flex-wrap items-baseline gap-x-3 gap-y-1 text-sm">
                                    <span className="font-mono text-xs text-kiln-text">{approval.job}</span>
                                    <StatusBadge status={approval.decision === 'approved' ? 'succeeded' : 'failed'} />
                                    <span className="font-mono text-xs text-kiln-muted">
                                        by {approval.approver?.name ?? 'unknown'}
                                        {approval.role ? ` (role ${approval.role})` : ' (deploy gate)'}
                                        {approval.decided_at && ` · ${new Date(approval.decided_at).toLocaleString()}`}
                                    </span>
                                </li>
                            ))}
                    </ul>
                </Card>
            )}

            <section className="mt-8">
                <h2 className="mb-3 font-mono text-xs uppercase tracking-wider text-kiln-muted">history</h2>
                <ol className="space-y-1 border-l border-kiln-border pl-5">
                    {journey.map((event) => (
                        <li key={event.id} className="relative py-1">
                            <span className="absolute -left-[23px] top-3 h-1.5 w-1.5 rounded-full bg-ember" />
                            <p className="break-words font-mono text-xs text-kiln-dim">
                                {kindLabel(event.kind)} — {event.summary}
                                {event.actor?.name ? ` · ${event.actor.name}` : ''}
                            </p>
                        </li>
                    ))}
                </ol>
            </section>
        </div>
    );
}
