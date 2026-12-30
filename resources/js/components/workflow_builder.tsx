import { Form, Link, usePage } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import type { SharedProps } from '../types';
import { Button } from './button';
import { KilnMark } from './kiln_mark';
import {
    emptyForm,
    formFromModel,
    slug,
    tomlFromForm,
    type FormState,
    type InputRow,
    type JobRow,
    type StepRow,
    type TriggerName,
    type TriggerRow,
} from './workflow_toml';

type BuilderProps = {
    repository: { id: number; name: string };
    can_admin: boolean;
    mode: 'new' | 'edit';
    path?: string;
    initialRaw?: string;
    initialModel?: unknown;
    unrepresentable?: string | null;
    parseError?: string | null;
};

const TRIGGER_NAMES: TriggerName[] = ['push', 'change_request', 'manual', 'schedule'];

const newStepRow = (): StepRow => ({ kind: 'run', value: '', required: false, model: '', file: false, role: 'write' });

const newInputRow = (): InputRow => ({
    name: '',
    type: 'string',
    required: false,
    default: '',
    choices: '',
    description: '',
});

/// The workflow builder shared by the new and edit pages. The raw TOML
/// buffer is the single submitted payload — the source of truth on save.
/// The structured form regenerates the buffer on every change; switching
/// to raw never loses form edits, and switching back to the form warns when
/// the raw buffer holds edits the form hasn't parsed back.
export function WorkflowBuilder({
    repository,
    can_admin,
    mode,
    path,
    initialRaw,
    initialModel,
    unrepresentable,
    parseError,
}: BuilderProps) {
    const [form, setForm] = useState<FormState>(() =>
        mode === 'edit' && initialModel && typeof initialModel === 'object'
            ? formFromModel(
                  initialModel as Parameters<typeof formFromModel>[0],
                  path
                      ? slug(
                            path
                                .split('/')
                                .pop()!
                                .replace(/\.toml$/, ''),
                        )
                      : 'workflow',
              )
            : emptyForm(),
    );
    const [raw, setRaw] = useState(initialRaw ?? '');
    const [tab, setTab] = useState<'form' | 'raw'>(() => {
        if (mode === 'edit' && (!initialModel || unrepresentable || parseError)) return 'raw';
        return 'form';
    });

    const flashError = usePage<SharedProps>().props.flash?.error;

    const toml = tab === 'form' ? tomlFromForm(form) : raw;

    const switchTab = (next: 'form' | 'raw') => {
        if (next === tab) return;

        if (next === 'raw') {
            // The form's edits are the buffer now — nothing is lost.
            setRaw(tomlFromForm(form));
            setTab('raw');
            return;
        }

        // Raw is the source of truth on save, but the form can't parse raw
        // text back: switching would overwrite unsynced raw edits, so ask.
        if (raw !== tomlFromForm(form)) {
            const proceed = window.confirm(
                'The raw TOML has edits the form has not parsed back. Switching to the form discards them from the form (the raw buffer is what gets saved). Switch anyway?',
            );

            if (!proceed) return;
        }

        setTab('form');
    };

    const update = (patch: Partial<FormState>) => setForm((current) => ({ ...current, ...patch }));

    const updateTrigger = (index: number, patch: Partial<TriggerRow>) =>
        update({
            triggers: form.triggers.map((trigger, i) => (i === index ? { ...trigger, ...patch } : trigger)),
        });

    const toggleTrigger = (name: TriggerName) =>
        update({
            triggers: form.triggers.some((trigger) => trigger.name === name)
                ? form.triggers.filter((trigger) => trigger.name !== name)
                : [...form.triggers, { name, branches: '', cron: '' }],
        });

    const updateInput = (index: number, patch: Partial<InputRow>) =>
        update({ inputs: form.inputs.map((input, i) => (i === index ? { ...input, ...patch } : input)) });

    const updateJob = (index: number, patch: Partial<JobRow>) =>
        update({ jobs: form.jobs.map((job, i) => (i === index ? { ...job, ...patch } : job)) });

    const updateStep = (jobIndex: number, stepIndex: number, patch: Partial<StepRow>) =>
        updateJob(jobIndex, {
            steps: form.jobs[jobIndex].steps.map((step, i) => (i === stepIndex ? { ...step, ...patch } : step)),
        });

    const ready = useMemo(
        () =>
            form.triggers.length > 0 &&
            form.jobs.every(
                (job) => job.key.trim().length > 0 && job.steps.some((step) => step.value.trim().length > 0),
            ),
        [form],
    );

    const field = 'rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs text-kiln-text';
    const label = 'font-mono text-[10px] text-kiln-muted';
    const heading = 'font-mono text-xs uppercase tracking-wider text-kiln-muted';
    const filePath = path ?? `.kiln/workflows/${slug(form.name)}.toml`;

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
                <h1 className="font-mono text-xl text-ember-bright">
                    {mode === 'edit' ? 'edit workflow' : 'new workflow'}
                </h1>
            </header>
            <p className="mt-1 text-sm text-kiln-dim">
                This form writes <span className="font-mono text-kiln-text">{filePath}</span> through a change request.
                The TOML file is the source of truth; the preview is exactly what lands.
            </p>

            <div className="mt-4 flex items-center gap-2 font-mono text-xs">
                <button
                    type="button"
                    onClick={() => switchTab('form')}
                    disabled={tab === 'form' || Boolean(unrepresentable)}
                    title={unrepresentable ?? undefined}
                    className={`rounded-md border px-3 py-1.5 ${
                        tab === 'form'
                            ? 'border-ember bg-ember text-kiln-bg'
                            : 'border-kiln-border bg-kiln-surface text-kiln-dim hover:text-kiln-text'
                    } disabled:cursor-not-allowed disabled:opacity-50`}
                >
                    form
                </button>
                <button
                    type="button"
                    onClick={() => switchTab('raw')}
                    className={`rounded-md border px-3 py-1.5 ${
                        tab === 'raw'
                            ? 'border-ember bg-ember text-kiln-bg'
                            : 'border-kiln-border bg-kiln-surface text-kiln-dim hover:text-kiln-text'
                    }`}
                >
                    raw toml
                </button>
                {tab === 'raw' && (
                    <span className="text-kiln-muted">editing the full file — what you type is what gets saved</span>
                )}
            </div>

            {unrepresentable && (
                <p className="mt-3 rounded border border-ember/50 bg-kiln-surface p-3 font-mono text-xs text-ember-bright">
                    This file uses a shape the form can't represent ({unrepresentable}), so it opens in raw mode —
                    saving in raw mode keeps the file exact instead of corrupting it.
                </p>
            )}
            {parseError && (
                <p className="mt-3 rounded border border-kiln-danger/60 bg-kiln-surface p-3 font-mono text-xs text-kiln-danger">
                    This file doesn't parse, so the form can't prefill it: {parseError}
                </p>
            )}

            <div className="mt-6 grid gap-6 lg:grid-cols-[1fr_1fr]">
                <Form action={`/repositories/${repository.id}/workflows`} method="post" className="space-y-5">
                    {({ errors, processing }) => (
                        <>
                            {mode === 'edit' ? (
                                <input type="hidden" name="path" value={path} />
                            ) : (
                                <input type="hidden" name="name" value={slug(form.name)} />
                            )}
                            <input type="hidden" name="toml" value={toml} />

                            {tab === 'raw' && (
                                <section className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                                    <p className={heading}>raw toml — {filePath}</p>
                                    <textarea
                                        aria-label="raw workflow toml"
                                        value={raw}
                                        onChange={(event) => setRaw(event.target.value)}
                                        rows={24}
                                        spellCheck={false}
                                        className={`mt-2 w-full rounded border border-kiln-border bg-kiln-bg p-2 font-mono text-xs text-kiln-text ${field}`}
                                    />
                                    <p className="mt-1 font-mono text-[10px] text-kiln-muted">
                                        saved through the strict parser — invalid TOML is refused with the file and
                                        field named and never creates a change request
                                    </p>
                                </section>
                            )}

                            {tab === 'form' && (
                                <>
                                    <section className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                                        <label htmlFor="workflow-name" className={heading}>
                                            workflow name
                                        </label>
                                        <input
                                            id="workflow-name"
                                            value={form.name}
                                            onChange={(event) => update({ name: event.target.value })}
                                            placeholder="Nightly sweep"
                                            className={`mt-2 w-full ${field}`}
                                        />
                                        <p className="mt-1 font-mono text-[10px] text-kiln-muted">{filePath}</p>
                                        <label className="mt-3 block">
                                            <span className={`font-mono text-xs text-kiln-muted`}>
                                                concurrency group (optional)
                                            </span>
                                            <input
                                                value={form.concurrency}
                                                onChange={(event) => update({ concurrency: event.target.value })}
                                                placeholder="deploy-production"
                                                className={`mt-1 w-full ${field}`}
                                            />
                                            <span className="font-mono text-[10px] text-kiln-muted">
                                                one run in this group runs at a time; the rest wait queued
                                            </span>
                                        </label>
                                    </section>

                                    <section className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                                        <p className={heading}>triggers</p>
                                        <div className="mt-2 flex flex-wrap gap-3 font-mono text-xs">
                                            {TRIGGER_NAMES.map((name) => (
                                                <label key={name} className="flex items-center gap-1.5">
                                                    <input
                                                        type="checkbox"
                                                        checked={form.triggers.some((trigger) => trigger.name === name)}
                                                        onChange={() => toggleTrigger(name)}
                                                        className="accent-ember"
                                                    />
                                                    {name}
                                                </label>
                                            ))}
                                        </div>
                                        {form.triggers.map((trigger, index) => (
                                            <div key={trigger.name} className="mt-3 grid gap-2 sm:grid-cols-2">
                                                <label>
                                                    <span className={label}>
                                                        branches for {trigger.name} (comma separated, optional)
                                                    </span>
                                                    <input
                                                        value={trigger.branches}
                                                        onChange={(event) =>
                                                            updateTrigger(index, { branches: event.target.value })
                                                        }
                                                        placeholder="main, releases/*"
                                                        className={`mt-1 w-full ${field}`}
                                                    />
                                                </label>
                                                {trigger.name === 'schedule' && (
                                                    <label>
                                                        <span className={label}>cron (UTC)</span>
                                                        <input
                                                            value={trigger.cron}
                                                            onChange={(event) =>
                                                                updateTrigger(index, { cron: event.target.value })
                                                            }
                                                            placeholder="0 3 * * *"
                                                            className={`mt-1 w-full ${field}`}
                                                        />
                                                    </label>
                                                )}
                                            </div>
                                        ))}
                                    </section>

                                    <section className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                                        <div className="flex items-center justify-between">
                                            <p className={heading}>manual inputs</p>
                                            <button
                                                type="button"
                                                onClick={() => update({ inputs: [...form.inputs, newInputRow()] })}
                                                className="font-mono text-xs text-ember-bright hover:text-ember-bright"
                                            >
                                                + add input
                                            </button>
                                        </div>
                                        {form.inputs.length === 0 && (
                                            <p className="mt-2 font-mono text-[10px] text-kiln-muted">
                                                no inputs — a manual run needs nothing extra
                                            </p>
                                        )}
                                        {form.inputs.map((input, index) => (
                                            <div
                                                key={index}
                                                className="mt-3 rounded border border-kiln-border bg-kiln-bg p-2"
                                            >
                                                <div className="grid gap-2 sm:grid-cols-3">
                                                    <label>
                                                        <span className={label}>name</span>
                                                        <input
                                                            value={input.name}
                                                            onChange={(event) =>
                                                                updateInput(index, { name: event.target.value })
                                                            }
                                                            placeholder="environment"
                                                            className={`mt-1 w-full ${field}`}
                                                        />
                                                    </label>
                                                    <label>
                                                        <span className={label}>type</span>
                                                        <select
                                                            value={input.type}
                                                            onChange={(event) =>
                                                                updateInput(index, {
                                                                    type: event.target.value as InputRow['type'],
                                                                })
                                                            }
                                                            className={`mt-1 w-full ${field}`}
                                                        >
                                                            <option value="string">string</option>
                                                            <option value="number">number</option>
                                                            <option value="boolean">boolean</option>
                                                            <option value="choice">choice</option>
                                                        </select>
                                                    </label>
                                                    <label className="flex items-end gap-1.5 pb-1 font-mono text-xs text-kiln-muted">
                                                        <input
                                                            type="checkbox"
                                                            checked={input.required}
                                                            onChange={(event) =>
                                                                updateInput(index, { required: event.target.checked })
                                                            }
                                                            className="accent-ember"
                                                        />
                                                        required
                                                    </label>
                                                    <label>
                                                        <span className={label}>default (optional)</span>
                                                        <input
                                                            value={input.default}
                                                            onChange={(event) =>
                                                                updateInput(index, { default: event.target.value })
                                                            }
                                                            className={`mt-1 w-full ${field}`}
                                                        />
                                                    </label>
                                                    {input.type === 'choice' && (
                                                        <label>
                                                            <span className={label}>choices (comma separated)</span>
                                                            <input
                                                                value={input.choices}
                                                                onChange={(event) =>
                                                                    updateInput(index, { choices: event.target.value })
                                                                }
                                                                placeholder="dev, staging, prod"
                                                                className={`mt-1 w-full ${field}`}
                                                            />
                                                        </label>
                                                    )}
                                                    <label>
                                                        <span className={label}>description (optional)</span>
                                                        <input
                                                            value={input.description}
                                                            onChange={(event) =>
                                                                updateInput(index, { description: event.target.value })
                                                            }
                                                            className={`mt-1 w-full ${field}`}
                                                        />
                                                    </label>
                                                </div>
                                                {form.inputs.length > 0 && (
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            update({
                                                                inputs: form.inputs.filter((_, i) => i !== index),
                                                            })
                                                        }
                                                        className="mt-2 font-mono text-xs text-kiln-muted hover:text-kiln-danger"
                                                    >
                                                        remove input
                                                    </button>
                                                )}
                                            </div>
                                        ))}
                                    </section>

                                    <section className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                                        <label className="flex items-center gap-2">
                                            <input
                                                type="checkbox"
                                                checked={form.review.enabled}
                                                onChange={(event) =>
                                                    update({
                                                        review: { ...form.review, enabled: event.target.checked },
                                                    })
                                                }
                                                className="accent-ember"
                                            />
                                            <span className={heading}>review table ([review], optional)</span>
                                        </label>
                                        {form.review.enabled && (
                                            <div className="mt-2 grid gap-2 sm:grid-cols-2">
                                                <label>
                                                    <span className={label}>
                                                        approvals (distinct human approvers, &gt;= 1)
                                                    </span>
                                                    <input
                                                        value={form.review.approvals}
                                                        onChange={(event) =>
                                                            update({
                                                                review: {
                                                                    ...form.review,
                                                                    approvals: event.target.value,
                                                                },
                                                            })
                                                        }
                                                        placeholder="2"
                                                        className={`mt-1 w-full ${field}`}
                                                    />
                                                </label>
                                                <label>
                                                    <span className={label}>agent report counts as a slot</span>
                                                    <select
                                                        value={form.review.agent}
                                                        onChange={(event) =>
                                                            update({
                                                                review: {
                                                                    ...form.review,
                                                                    agent: event.target.value as '' | 'true' | 'false',
                                                                },
                                                            })
                                                        }
                                                        className={`mt-1 w-full ${field}`}
                                                    >
                                                        <option value="">unset</option>
                                                        <option value="true">true</option>
                                                        <option value="false">false</option>
                                                    </select>
                                                </label>
                                            </div>
                                        )}
                                    </section>

                                    {form.jobs.map((job, jobIndex) => (
                                        <section
                                            key={jobIndex}
                                            className="rounded-lg border border-kiln-border bg-kiln-surface p-4"
                                        >
                                            <div className="flex items-center justify-between">
                                                <p className={heading}>job</p>
                                                {form.jobs.length > 1 && (
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            update({ jobs: form.jobs.filter((_, i) => i !== jobIndex) })
                                                        }
                                                        className="font-mono text-xs text-kiln-muted hover:text-kiln-danger"
                                                    >
                                                        remove job
                                                    </button>
                                                )}
                                            </div>

                                            <div className="mt-2 grid gap-2 sm:grid-cols-2">
                                                <label>
                                                    <span className={label}>key (the [jobs.&lt;key&gt;] name)</span>
                                                    <input
                                                        value={job.key}
                                                        onChange={(event) =>
                                                            updateJob(jobIndex, { key: event.target.value })
                                                        }
                                                        placeholder="build"
                                                        className={`mt-1 w-full ${field}`}
                                                    />
                                                </label>
                                                <label>
                                                    <span className={label}>needs (comma separated)</span>
                                                    <input
                                                        value={job.needs}
                                                        onChange={(event) =>
                                                            updateJob(jobIndex, { needs: event.target.value })
                                                        }
                                                        className={`mt-1 w-full ${field}`}
                                                    />
                                                </label>
                                                {can_admin && (
                                                    <label>
                                                        <span className={label}>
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
                                                )}
                                                <label>
                                                    <span className={label}>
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
                                                    <span className={label}>outputs (name=path per line)</span>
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
                                                    <span className={label}>artifacts (one path per line)</span>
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
                                                    <span className={label}>timeout (minutes, optional)</span>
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
                                                                        kind: event.target.value as StepRow['kind'],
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
                                                                    <label className="flex items-center gap-1 font-mono text-xs text-kiln-muted">
                                                                        <input
                                                                            type="checkbox"
                                                                            checked={step.file}
                                                                            onChange={(event) =>
                                                                                updateStep(jobIndex, stepIndex, {
                                                                                    file: event.target.checked,
                                                                                })
                                                                            }
                                                                            className="accent-ember"
                                                                        />
                                                                        file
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
                                                                            role: event.target.value as StepRow['role'],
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
                                                                            steps: job.steps.filter(
                                                                                (_, i) => i !== stepIndex,
                                                                            ),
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
                                                                updateStep(jobIndex, stepIndex, {
                                                                    value: event.target.value,
                                                                })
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
                                                    onClick={() =>
                                                        updateJob(jobIndex, { steps: [...job.steps, newStepRow()] })
                                                    }
                                                    className="font-mono text-xs text-ember-bright hover:text-ember-bright"
                                                >
                                                    + add step
                                                </button>
                                            </div>
                                        </section>
                                    ))}

                                    <button
                                        type="button"
                                        onClick={() =>
                                            update({
                                                jobs: [
                                                    ...form.jobs,
                                                    {
                                                        key: `job-${form.jobs.length + 1}`,
                                                        needs: '',
                                                        environment: '',
                                                        environmentVars: '',
                                                        outputs: '',
                                                        artifacts: '',
                                                        timeoutMinutes: '',
                                                        steps: [newStepRow()],
                                                    },
                                                ],
                                            })
                                        }
                                        className="font-mono text-xs text-ember-bright hover:text-ember-bright"
                                    >
                                        + add job
                                    </button>
                                </>
                            )}

                            {errors.name && <p className="text-xs text-kiln-danger">{errors.name}</p>}
                            {errors.path && <p className="text-xs text-kiln-danger">{errors.path}</p>}
                            {errors.toml && <p className="text-xs text-kiln-danger">{errors.toml}</p>}
                            {flashError && <p className="text-xs text-kiln-danger">{flashError}</p>}

                            {tab === 'form' && !ready && (
                                <p className="text-xs text-ember-bright">
                                    Give every job a key and at least one non-empty step, and pick at least one trigger.
                                </p>
                            )}

                            <Button
                                type="submit"
                                processing={processing}
                                disabled={
                                    tab === 'form' ? form.triggers.length === 0 || !ready : toml.trim().length === 0
                                }
                                className="px-4 py-2 text-xs"
                            >
                                {mode === 'edit' ? 'Save workflow change request' : 'Create workflow change request'}
                            </Button>
                        </>
                    )}
                </Form>

                <aside className="rounded-lg border border-kiln-border bg-kiln-surface p-4">
                    <p className={heading}>toml preview</p>
                    <pre className="mt-2 max-h-[640px] overflow-auto whitespace-pre-wrap font-mono text-xs text-kiln-dim">
                        {toml}
                    </pre>
                </aside>
            </div>
        </div>
    );
}
