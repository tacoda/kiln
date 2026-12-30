import { Form, Link } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import { Button } from '../../components/button';
import { KilnMark } from '../../components/kiln_mark';

type Trigger = 'push' | 'change_request' | 'manual' | 'schedule';
type StepKind = 'run' | 'agent' | 'person';

type Step = {
    kind: StepKind;
    value: string;
    required: boolean;
    model: string;
    role: 'read' | 'write' | 'admin';
};

type Job = {
    name: string;
    needs: string;
    environment: string;
    environmentVars: string;
    outputs: string;
    artifacts: string;
    timeoutMinutes: string;
    steps: Step[];
};

const slug = (value: string) =>
    value
        .toLowerCase()
        .trim()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '') || 'workflow';

const quote = (value: string) => JSON.stringify(value);

const stepLine = (step: Step) => {
    if (step.kind === 'run') {
        return `        { run = ${quote(step.value)} },`;
    }

    if (step.kind === 'agent') {
        const required = step.required ? ', required = true' : '';
        const model = step.model.trim() ? `, model = ${quote(step.model.trim())}` : '';
        return `        { uses = "kiln/agent", with = { prompt = ${quote(step.value)}${model} }${required} },`;
    }

    return `        { uses = "kiln/person", with = { message = ${quote(step.value)}, role = ${quote(step.role)} } },`;
};

const workflowToml = (name: string, concurrency: string, triggers: Trigger[], cron: string, jobs: Job[]) => {
    const lines: string[] = [`name = ${quote(name)}`, ''];

    if (concurrency.trim()) {
        lines.push(`concurrency = ${quote(concurrency.trim())}`);
    }

    if (triggers.includes('schedule')) {
        const entries = triggers
            .map((trigger) => (trigger === 'schedule' ? `schedule = { cron = ${quote(cron)} }` : `${trigger} = {}`))
            .join(', ');
        lines.push(`on = { ${entries} }`);
    } else {
        lines.push(`on = [${triggers.map(quote).join(', ')}]`);
    }

    for (const job of jobs) {
        lines.push('', `[jobs.${slug(job.name)}]`);

        const needs = job.needs
            .split(',')
            .map((need) => need.trim())
            .filter(Boolean)
            .map(slug);

        if (needs.length > 0) {
            lines.push(`needs = [${needs.map(quote).join(', ')}]`);
        }

        if (job.environment.trim()) {
            lines.push(`environment = ${quote(job.environment.trim())}`);
        }

        if (job.environmentVars.trim()) {
            lines.push(`environment_vars = ${quote(job.environmentVars.trim())}`);
        }

        const outputs = job.outputs
            .split('\n')
            .map((line) => line.trim())
            .filter(Boolean)
            .map((line) => {
                const [name, ...rest] = line.split('=');
                return [name.trim(), rest.join('=').trim()] as const;
            })
            .filter(([name, path]) => name && path);

        if (outputs.length > 0) {
            lines.push(`outputs = { ${outputs.map(([name, path]) => `${quote(name)} = ${quote(path)}`).join(', ')} }`);
        }

        const artifacts = job.artifacts
            .split('\n')
            .map((line) => line.trim())
            .filter(Boolean);

        if (artifacts.length > 0) {
            lines.push(`artifacts = [${artifacts.map(quote).join(', ')}]`);
        }

        if (/^[0-9]+$/.test(job.timeoutMinutes.trim()) && Number(job.timeoutMinutes) > 0) {
            lines.push(`timeout_minutes = ${Number(job.timeoutMinutes)}`);
        }

        const steps = job.steps.filter((step) => step.value.trim().length > 0);

        if (steps.length > 0) {
            lines.push('steps = [');
            for (const step of steps) {
                lines.push(stepLine(step));
            }
            lines.push(']');
        }
    }

    return lines.join('\n') + '\n';
};

const newStep = (): Step => ({ kind: 'run', value: '', required: false, model: '', role: 'write' });

const newJob = (index: number): Job => ({
    name: index === 0 ? 'build' : `job-${index + 1}`,
    needs: '',
    environment: '',
    environmentVars: '',
    outputs: '',
    artifacts: '',
    timeoutMinutes: '',
    steps: [newStep()],
});

export default function New({ repository }: { repository: { id: number; name: string } }) {
    const [name, setName] = useState('CI');
    const [concurrency, setConcurrency] = useState('');
    const [triggers, setTriggers] = useState<Trigger[]>(['push', 'change_request']);
    const [cron, setCron] = useState('0 3 * * *');
    const [jobs, setJobs] = useState<Job[]>([newJob(0)]);

    const toml = useMemo(
        () => workflowToml(name, concurrency, triggers, cron, jobs),
        [name, concurrency, triggers, cron, jobs],
    );
    const path = `.kiln/workflows/${slug(name)}.toml`;
    const ready = jobs.every(
        (job) => job.name.trim().length > 0 && job.steps.some((step) => step.value.trim().length > 0),
    );

    const toggle = (trigger: Trigger) => {
        setTriggers((current) =>
            current.includes(trigger) ? current.filter((item) => item !== trigger) : [...current, trigger],
        );
    };

    const updateJob = (index: number, patch: Partial<Job>) => {
        setJobs((current) => current.map((job, i) => (i === index ? { ...job, ...patch } : job)));
    };

    const updateStep = (jobIndex: number, stepIndex: number, patch: Partial<Step>) => {
        setJobs((current) =>
            current.map((job, i) =>
                i === jobIndex
                    ? {
                          ...job,
                          steps: job.steps.map((step, j) => (j === stepIndex ? { ...step, ...patch } : step)),
                      }
                    : job,
            ),
        );
    };

    const field = 'rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs text-kiln-text';

    return (
        <div className="mx-auto min-h-screen max-w-5xl bg-kiln-bg px-6 py-10 text-kiln-text">
            <Link
                href={`/repositories/${repository.id}?tab=workflows`}
                className="font-mono text-xs text-kiln-muted hover:text-kiln-text"
            >
                ← {repository.name} · workflows
            </Link>
            <header className="mt-2 flex items-center gap-2">
                <KilnMark className="h-6 w-6 text-ember" />
                <h1 className="font-mono text-xl text-ember-bright">new workflow</h1>
            </header>
            <p className="mt-1 text-sm text-kiln-dim">
                This form writes <span className="font-mono text-kiln-text">{path}</span> through a change request. The
                TOML file is the source of truth; the preview is exactly what lands.
            </p>

            <div className="mt-6 grid gap-6 lg:grid-cols-[1fr_1fr]">
                <Form action={`/repositories/${repository.id}/workflows`} method="post" className="space-y-5">
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="name" value={slug(name)} />
                            <input type="hidden" name="toml" value={toml} />

                            <section className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                                <label
                                    htmlFor="workflow-name"
                                    className="font-mono text-xs uppercase tracking-wider text-kiln-muted"
                                >
                                    workflow name
                                </label>
                                <input
                                    id="workflow-name"
                                    value={name}
                                    onChange={(event) => setName(event.target.value)}
                                    placeholder="Nightly sweep"
                                    className={`mt-2 w-full ${field}`}
                                />
                                <p className="mt-1 font-mono text-[10px] text-kiln-muted">{path}</p>
                                <label className="mt-3 block">
                                    <span className="font-mono text-xs text-kiln-muted">
                                        concurrency group (optional)
                                    </span>
                                    <input
                                        value={concurrency}
                                        onChange={(event) => setConcurrency(event.target.value)}
                                        placeholder="deploy-production"
                                        className={`mt-1 w-full ${field}`}
                                    />
                                    <span className="font-mono text-[10px] text-kiln-muted">
                                        one run in this group runs at a time; the rest wait queued
                                    </span>
                                </label>
                            </section>

                            <section className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                                <p className="font-mono text-xs uppercase tracking-wider text-kiln-muted">triggers</p>
                                <div className="mt-2 flex flex-wrap gap-3 font-mono text-xs">
                                    {(['push', 'change_request', 'manual', 'schedule'] as Trigger[]).map((trigger) => (
                                        <label key={trigger} className="flex items-center gap-1.5">
                                            <input
                                                type="checkbox"
                                                checked={triggers.includes(trigger)}
                                                onChange={() => toggle(trigger)}
                                                className="accent-ember"
                                            />
                                            {trigger}
                                        </label>
                                    ))}
                                </div>
                                {triggers.includes('schedule') && (
                                    <label className="mt-3 block">
                                        <span className="font-mono text-xs text-kiln-muted">cron (UTC)</span>
                                        <input
                                            value={cron}
                                            onChange={(event) => setCron(event.target.value)}
                                            className={`mt-1 w-full ${field}`}
                                        />
                                    </label>
                                )}
                            </section>

                            {jobs.map((job, jobIndex) => (
                                <section
                                    key={jobIndex}
                                    className="rounded-lg border border-kiln-border bg-kiln-surface p-4"
                                >
                                    <div className="flex items-center justify-between">
                                        <p className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                                            job
                                        </p>
                                        {jobs.length > 1 && (
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    setJobs((current) => current.filter((_, i) => i !== jobIndex))
                                                }
                                                className="font-mono text-xs text-kiln-muted hover:text-kiln-danger"
                                            >
                                                remove job
                                            </button>
                                        )}
                                    </div>

                                    <div className="mt-2 grid gap-2 sm:grid-cols-2">
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">name</span>
                                            <input
                                                value={job.name}
                                                onChange={(event) => updateJob(jobIndex, { name: event.target.value })}
                                                className={`mt-1 w-full ${field}`}
                                            />
                                        </label>
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                needs (comma separated)
                                            </span>
                                            <input
                                                value={job.needs}
                                                onChange={(event) => updateJob(jobIndex, { needs: event.target.value })}
                                                className={`mt-1 w-full ${field}`}
                                            />
                                        </label>
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                environment (deploy gate, optional)
                                            </span>
                                            <input
                                                value={job.environment}
                                                onChange={(event) =>
                                                    updateJob(jobIndex, { environment: event.target.value })
                                                }
                                                placeholder="production"
                                                className={`mt-1 w-full ${field}`}
                                            />
                                        </label>
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                environment variables (no gate, optional)
                                            </span>
                                            <input
                                                value={job.environmentVars}
                                                onChange={(event) =>
                                                    updateJob(jobIndex, { environmentVars: event.target.value })
                                                }
                                                placeholder="staging"
                                                className={`mt-1 w-full ${field}`}
                                            />
                                        </label>
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                outputs (name=path per line)
                                            </span>
                                            <textarea
                                                value={job.outputs}
                                                onChange={(event) =>
                                                    updateJob(jobIndex, { outputs: event.target.value })
                                                }
                                                rows={2}
                                                placeholder={'version=VERSION'}
                                                className={`mt-1 w-full ${field}`}
                                            />
                                        </label>
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                artifacts (one path per line)
                                            </span>
                                            <textarea
                                                value={job.artifacts}
                                                onChange={(event) =>
                                                    updateJob(jobIndex, { artifacts: event.target.value })
                                                }
                                                rows={2}
                                                placeholder={'dist\napp.tar.gz'}
                                                className={`mt-1 w-full ${field}`}
                                            />
                                        </label>
                                        <label>
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                timeout (minutes, optional)
                                            </span>
                                            <input
                                                value={job.timeoutMinutes}
                                                onChange={(event) =>
                                                    updateJob(jobIndex, { timeoutMinutes: event.target.value })
                                                }
                                                placeholder="30"
                                                className={`mt-1 w-full ${field}`}
                                            />
                                        </label>
                                    </div>

                                    <div className="mt-3 space-y-2">
                                        {job.steps.map((step, stepIndex) => (
                                            <div
                                                key={stepIndex}
                                                className="rounded border border-kiln-border bg-kiln-bg p-2"
                                            >
                                                <div className="flex items-center gap-2">
                                                    <select
                                                        aria-label="step kind"
                                                        value={step.kind}
                                                        onChange={(event) =>
                                                            updateStep(jobIndex, stepIndex, {
                                                                kind: event.target.value as StepKind,
                                                            })
                                                        }
                                                        className={field}
                                                    >
                                                        <option value="run">run</option>
                                                        <option value="agent">agent</option>
                                                        <option value="person">person</option>
                                                    </select>
                                                    {step.kind === 'agent' && (
                                                        <>
                                                            <label className="flex items-center gap-1 font-mono text-xs text-kiln-muted">
                                                                <input
                                                                    type="checkbox"
                                                                    checked={step.required}
                                                                    onChange={(event) =>
                                                                        updateStep(jobIndex, stepIndex, {
                                                                            required: event.target.checked,
                                                                        })
                                                                    }
                                                                    className="accent-ember"
                                                                />
                                                                required
                                                            </label>
                                                            <input
                                                                aria-label="model (optional)"
                                                                value={step.model}
                                                                onChange={(event) =>
                                                                    updateStep(jobIndex, stepIndex, {
                                                                        model: event.target.value,
                                                                    })
                                                                }
                                                                placeholder="model (optional)"
                                                                className={field}
                                                            />
                                                        </>
                                                    )}
                                                    {step.kind === 'person' && (
                                                        <select
                                                            aria-label="required role"
                                                            value={step.role}
                                                            onChange={(event) =>
                                                                updateStep(jobIndex, stepIndex, {
                                                                    role: event.target.value as Step['role'],
                                                                })
                                                            }
                                                            className={field}
                                                        >
                                                            <option value="read">read</option>
                                                            <option value="write">write</option>
                                                            <option value="admin">admin</option>
                                                        </select>
                                                    )}
                                                    {job.steps.length > 1 && (
                                                        <button
                                                            type="button"
                                                            onClick={() =>
                                                                updateJob(jobIndex, {
                                                                    steps: job.steps.filter((_, i) => i !== stepIndex),
                                                                })
                                                            }
                                                            className="ml-auto font-mono text-xs text-kiln-muted hover:text-kiln-danger"
                                                        >
                                                            remove
                                                        </button>
                                                    )}
                                                </div>
                                                <textarea
                                                    aria-label="step command or prompt"
                                                    value={step.value}
                                                    onChange={(event) =>
                                                        updateStep(jobIndex, stepIndex, { value: event.target.value })
                                                    }
                                                    rows={2}
                                                    placeholder={
                                                        step.kind === 'run'
                                                            ? 'cargo test -- --test-threads=1'
                                                            : step.kind === 'agent'
                                                              ? 'review the diff and comment on findings'
                                                              : 'approve the deploy to production?'
                                                    }
                                                    className={`mt-2 w-full ${field}`}
                                                />
                                            </div>
                                        ))}
                                        <button
                                            type="button"
                                            onClick={() => updateJob(jobIndex, { steps: [...job.steps, newStep()] })}
                                            className="font-mono text-xs text-ember-bright hover:text-ember-bright"
                                        >
                                            + add step
                                        </button>
                                    </div>
                                </section>
                            ))}

                            <button
                                type="button"
                                onClick={() => setJobs((current) => [...current, newJob(current.length)])}
                                className="font-mono text-xs text-ember-bright hover:text-ember-bright"
                            >
                                + add job
                            </button>

                            {errors.name && <p className="text-xs text-kiln-danger">{errors.name}</p>}
                            {errors.toml && <p className="text-xs text-kiln-danger">{errors.toml}</p>}

                            {!ready && (
                                <p className="text-xs text-ember-bright">
                                    Give every job a name and at least one non-empty step.
                                </p>
                            )}

                            <Button
                                type="submit"
                                processing={processing}
                                disabled={triggers.length === 0 || !ready}
                                className="px-4 py-2 text-xs"
                            >
                                Create workflow change request
                            </Button>
                        </>
                    )}
                </Form>

                <aside className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                    <p className="font-mono text-xs uppercase tracking-wider text-kiln-muted">toml preview</p>
                    <pre className="mt-2 max-h-[640px] overflow-auto whitespace-pre-wrap font-mono text-xs text-kiln-dim">
                        {toml}
                    </pre>
                </aside>
            </div>
        </div>
    );
}
