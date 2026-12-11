import { useEcho } from '@laravel/echo-react';
import { Form, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Cone, ConeState } from '../../components/cone';
import { HeatDial } from '../../components/heat_dial';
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
    repository: { name: string };
    steps: Step[];
};

type LogAppended = {
    step: string;
    text: string;
};

const statusColor = (status: string) =>
    status === 'succeeded'
        ? 'text-emerald-400'
        : status === 'failed'
          ? 'text-red-400'
          : status === 'running'
            ? 'text-amber-300'
            : 'text-zinc-500';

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

function fileSize(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

type Props = {
    build?: Build | null;
    sessions: Session[];
    outputs?: BuildOutput[] | null;
    artifacts?: BuildArtifact[] | null;
    pending_deploy_jobs: string[];
    fixable_change_request_id: number | null;
    can_write: boolean;
    journey: JourneyEvent[];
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
    fixable_change_request_id,
    can_write,
    journey,
}: Props) {
    const [tail, setTail] = useState<Record<string, string>>({});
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
                <p className="font-mono text-xs text-kiln-muted">loading the firing…</p>
            </div>
        );
    }

    return (
        <div className="mx-auto max-w-4xl">
            <div className="flex items-start justify-between gap-4">
                <div>
                    <h1 className="font-mono text-xl text-amber-400">
                        {build.repository.name} · run #{build.id}
                        {build.workflow_name && (
                            <span className="ml-2 text-sm text-zinc-400">{build.workflow_name}</span>
                        )}
                    </h1>
                    <p className="mt-1 font-mono text-xs text-zinc-500">
                        {build.branch} @ {build.sha.slice(0, 7)}
                        {build.trigger !== 'push' && <span className="ml-2 text-zinc-400">{build.trigger}</span>}
                    </p>
                    {build.inputs && Object.keys(build.inputs).length > 0 && (
                        <div className="mt-2 flex flex-wrap gap-2">
                            {Object.entries(build.inputs).map(([name, value]) => (
                                <span
                                    key={name}
                                    className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-xs text-zinc-400"
                                >
                                    {name}: {String(value)}
                                </span>
                            ))}
                        </div>
                    )}
                </div>
                <div className="flex items-start gap-3">
                    <HeatDial
                        passed={build.steps.filter((step) => step.status === 'succeeded').length}
                        total={build.steps.length}
                        status={build.status as 'running' | 'succeeded' | 'failed' | 'pending'}
                        label={`firing #${build.id}: ${build.status}`}
                    />
                    <Cone
                        state={build.status as ConeState}
                        label={`firing #${build.id}: ${build.status}`}
                        className="h-10 w-10"
                    />
                </div>
            </div>

            {build.workflow_path && <p className="mt-3 font-mono text-xs text-zinc-600">{build.workflow_path}</p>}

            <div className="mt-8 space-y-6">
                {groupSteps(build.steps).map((group) => {
                    const status = groupStatus(group.steps);

                    return (
                        <section key={group.name} className="relative border-l border-zinc-800 pl-6">
                            <span
                                className={`absolute -left-[5px] top-2 h-2.5 w-2.5 rounded-full ${
                                    status === 'failed'
                                        ? 'bg-red-500'
                                        : status === 'running'
                                          ? 'bg-amber-400'
                                          : status === 'succeeded'
                                            ? 'bg-emerald-500'
                                            : 'bg-zinc-700'
                                }`}
                            />
                            <header className="flex items-center justify-between gap-3">
                                <h2 className="font-mono text-sm text-amber-300">{group.name}</h2>
                                <span className="flex items-center gap-2 font-mono text-xs">
                                    <span className="text-zinc-600">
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
                                        className="overflow-hidden rounded-lg border border-zinc-800 bg-zinc-900/60"
                                    >
                                        <header className="flex items-center justify-between border-b border-zinc-800 px-4 py-2">
                                            <span className="flex items-center gap-2 font-mono text-xs text-zinc-300">
                                                <Cone
                                                    state={step.status as ConeState}
                                                    label={`step ${step.name}: ${step.status}`}
                                                />
                                                {stepPlacement(step.name).label}
                                            </span>
                                            <span className="flex items-center gap-2 font-mono text-xs">
                                                {duration(step) && (
                                                    <span className="text-zinc-600">{duration(step)}</span>
                                                )}
                                                <span className={statusColor(step.status)}>{step.status}</span>
                                            </span>
                                        </header>
                                        <pre className="max-h-96 overflow-auto px-4 py-3 font-mono text-xs whitespace-pre-wrap text-zinc-300">
                                            {(step.output ?? '') + (tail[step.name] ?? '') || 'no output yet'}
                                        </pre>
                                    </section>
                                ))}
                            </div>
                        </section>
                    );
                })}

                {(outputs?.length ?? 0) > 0 && (
                    <section className="mt-8 rounded-lg border border-zinc-800 p-5">
                        <h2 className="mb-3 text-sm font-medium text-zinc-300">job outputs</h2>
                        <ul className="space-y-1">
                            {outputs?.map((output) => (
                                <li key={output.id} className="flex items-baseline gap-2 text-sm">
                                    <span className="font-mono text-xs text-zinc-500">
                                        {output.job} / {output.name}
                                    </span>
                                    <span className="font-mono text-xs text-zinc-200">{output.value}</span>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}

                {(artifacts?.length ?? 0) > 0 && (
                    <section className="mt-8 rounded-lg border border-zinc-800 p-5">
                        <h2 className="mb-3 text-sm font-medium text-zinc-300">artifacts</h2>
                        <ul className="space-y-1">
                            {artifacts?.map((artifact) => (
                                <li key={artifact.id} className="flex items-baseline gap-3 text-sm">
                                    <a
                                        href={`/builds/${build.id}/artifacts/${artifact.id}`}
                                        className="font-mono text-xs text-amber-300 hover:underline"
                                    >
                                        {artifact.path}
                                    </a>
                                    <span className="font-mono text-xs text-zinc-500">{artifact.job}</span>
                                    <span className="font-mono text-xs text-zinc-600">{fileSize(artifact.size)}</span>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}

                {sessions.length > 0 && (
                    <section className="mt-8 rounded-lg border border-zinc-800 p-5">
                        <h2 className="mb-3 text-sm font-medium text-zinc-300">the sessions this run spawned</h2>
                        <ul className="space-y-2">
                            {sessions.map((session) => (
                                <li key={session.id} className="flex items-center gap-3 text-sm">
                                    <Link
                                        href={`/agent-runs/${session.id}`}
                                        className="font-mono text-amber-300 hover:underline"
                                    >
                                        session #{session.id}
                                    </Link>
                                    <span className="truncate font-mono text-xs text-zinc-500">{session.prompt}</span>
                                    <span className="font-mono text-xs text-zinc-600">
                                        {session.input_tokens + session.output_tokens} tokens
                                    </span>
                                    <StatusBadge status={session.status} />
                                </li>
                            ))}
                        </ul>
                    </section>
                )}

                {can_write && (build.status === 'queued' || build.status === 'running') && (
                    <section className="rounded-lg border border-zinc-800 p-5">
                        <h2 className="mb-3 text-sm font-medium text-zinc-300">cancel this run</h2>
                        <p className="mb-3 text-xs text-zinc-400">
                            Stops the workflow and marks pending and running steps cancelled.
                        </p>
                        <Form action={`/builds/${build.id}/cancels`} method="post">
                            {({ processing }) => (
                                <button
                                    type="submit"
                                    disabled={processing}
                                    onClick={(event) => {
                                        if (!confirm('Cancel this firing?')) {
                                            event.preventDefault();
                                        }
                                    }}
                                    className="rounded-md border border-red-900 px-4 py-1.5 font-mono text-xs text-red-300 hover:border-red-700 disabled:opacity-50"
                                >
                                    cancel run
                                </button>
                            )}
                        </Form>
                    </section>
                )}

                {can_write && (build.status === 'failed' || build.status === 'succeeded') && (
                    <section className="rounded-lg border border-zinc-800 p-5">
                        <h2 className="mb-3 text-sm font-medium text-zinc-300">run it again</h2>
                        <p className="mb-3 text-xs text-zinc-400">
                            The same commit, the same trigger
                            {build.inputs && Object.keys(build.inputs).length > 0 && ', the same inputs'} — a new
                            firing, the old one stays on the record.
                        </p>
                        <Form action={`/builds/${build.id}/re-runs`} method="post">
                            {({ processing }) => (
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-md border border-zinc-700 px-4 py-1.5 font-mono text-xs text-zinc-300 hover:border-zinc-500 disabled:opacity-50"
                                >
                                    re-run
                                </button>
                            )}
                        </Form>
                    </section>
                )}

                {fixable_change_request_id && (
                    <section className="rounded-lg border border-amber-800 bg-amber-950/40 p-5">
                        <h2 className="mb-3 text-sm font-medium text-amber-300">let the kiln heal this</h2>
                        <p className="mb-3 text-xs text-zinc-400">
                            An agent gets the failing logs and works in the change request's worktree — its fix commits
                            and re-fires the checks.
                        </p>
                        <Form action={`/builds/${build.id}/agent-fix`} method="post">
                            {({ processing }) => (
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-md bg-amber-500 px-4 py-1.5 text-xs font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                                >
                                    send the logs to an agent
                                </button>
                            )}
                        </Form>
                    </section>
                )}

                <section className="mt-8 rounded-lg border border-zinc-800 p-5">
                    <h2 className="mb-3 text-sm font-medium text-zinc-300">Dispatch an agent</h2>
                    <Form action={`/builds/${build.id}/agent-runs`} method="post" className="space-y-2">
                        {({ processing }) => (
                            <>
                                <textarea
                                    name="prompt"
                                    rows={2}
                                    placeholder="What should the agent look at?"
                                    className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-md bg-amber-500 px-4 py-1.5 text-xs font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                                >
                                    Dispatch
                                </button>
                            </>
                        )}
                    </Form>
                </section>
            </div>
            {can_write && pending_deploy_jobs.length > 0 && (
                <section className="mt-8 rounded-lg border border-amber-800 bg-amber-950/40 p-4">
                    <p className="font-mono text-xs text-amber-300">awaiting a person&apos;s decision</p>
                    {pending_deploy_jobs.map((job) => (
                        <div key={job} className="mt-3 flex items-center gap-2">
                            <span className="font-mono text-sm text-zinc-200">{job}</span>
                            <Form
                                action={`/builds/${build.id}/deploy-approvals`}
                                method="post"
                                className="flex items-center gap-2"
                            >
                                <input type="hidden" name="job" value={job} />
                                <input type="hidden" name="decision" value="approved" />
                                <button
                                    type="submit"
                                    className="rounded-md bg-emerald-600 px-3 py-1.5 text-xs font-medium text-zinc-50 hover:bg-emerald-500"
                                >
                                    Approve
                                </button>
                            </Form>
                            <Form
                                action={`/builds/${build.id}/deploy-approvals`}
                                method="post"
                                className="flex items-center gap-2"
                            >
                                <input type="hidden" name="job" value={job} />
                                <input type="hidden" name="decision" value="rejected" />
                                <button
                                    type="submit"
                                    className="rounded-md border border-red-800 px-3 py-1.5 text-xs font-medium text-red-300 hover:bg-red-950"
                                >
                                    Reject
                                </button>
                            </Form>
                        </div>
                    ))}
                </section>
            )}

            <section className="mt-8">
                <h2 className="mb-3 font-mono text-xs uppercase tracking-wider text-zinc-500">journey</h2>
                <ol className="space-y-1 border-l border-zinc-800 pl-5">
                    {journey.map((event) => (
                        <li key={event.id} className="relative py-1">
                            <span className="absolute -left-[23px] top-3 h-1.5 w-1.5 rounded-full bg-amber-500" />
                            <p className="font-mono text-xs text-zinc-400">
                                {event.kind} — {event.summary}
                            </p>
                        </li>
                    ))}
                </ol>
            </section>
        </div>
    );
}
