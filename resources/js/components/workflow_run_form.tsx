import { useState } from 'react';
import { Form } from '@inertiajs/react';

import { Button } from './button';

export type WorkflowInput = {
    name: string;
    type: string;
    required: boolean;
    default: unknown;
    choices: string[] | null;
    description: string | null;
};

export type RunFormWorkflow = {
    path: string;
    inputs: WorkflowInput[];
};

export type RunFormBranch = { name: string };

/// The manual Run form, shared by the repository Workflows tab and the
/// workflow's own page: the branch picker, one field per declared input, and
/// the hidden workflow path and JSON inputs payload. `disabled` with a reason
/// (a paused workflow) disables the submit and explains why.
export function WorkflowRunForm({
    repositoryId,
    workflow,
    branches,
    defaultBranch,
    disabled = false,
    disabledReason,
}: {
    repositoryId: number;
    workflow: RunFormWorkflow;
    branches: RunFormBranch[];
    defaultBranch: string;
    disabled?: boolean;
    disabledReason?: string;
}) {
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

    const field = 'rounded border border-kiln-border-bright bg-kiln-surface px-2 py-1 font-mono text-xs text-kiln-text';

    return (
        <Form action={`/repositories/${repositoryId}/workflow-runs`} method="post" className="space-y-2">
            {({ processing }) => (
                <>
                    <label className="flex flex-wrap items-center gap-2">
                        <span className="shrink-0 font-mono text-xs text-zinc-500">branch</span>
                        <select
                            name="branch"
                            defaultValue={defaultBranch}
                            disabled={disabled}
                            className={`${field} min-w-0 max-w-full`}
                        >
                            {branches.map((branch) => (
                                <option key={branch.name} value={branch.name}>
                                    {branch.name}
                                </option>
                            ))}
                        </select>
                    </label>
                    {workflow.inputs.map((input) => (
                        <label
                            key={input.name}
                            className="flex flex-wrap items-center gap-2"
                            title={input.description ?? undefined}
                        >
                            <span className="shrink-0 font-mono text-xs text-kiln-muted">{input.name}</span>
                            {input.type === 'choice' ? (
                                <select
                                    className={`${field} min-w-0 max-w-full`}
                                    value={values[input.name]}
                                    disabled={disabled}
                                    onChange={(event) => setValues({ ...values, [input.name]: event.target.value })}
                                >
                                    {(input.choices ?? []).map((choice) => (
                                        <option key={choice}>{choice}</option>
                                    ))}
                                </select>
                            ) : input.type === 'boolean' ? (
                                <select
                                    className={`${field} min-w-0 max-w-full`}
                                    value={values[input.name] || 'false'}
                                    disabled={disabled}
                                    onChange={(event) => setValues({ ...values, [input.name]: event.target.value })}
                                >
                                    <option>true</option>
                                    <option>false</option>
                                </select>
                            ) : (
                                <input
                                    type={input.type === 'number' ? 'number' : 'text'}
                                    className={`${field} min-w-0 max-w-full`}
                                    required={input.required}
                                    disabled={disabled}
                                    value={values[input.name]}
                                    onChange={(event) => setValues({ ...values, [input.name]: event.target.value })}
                                />
                            )}
                        </label>
                    ))}
                    <input type="hidden" name="workflow" value={workflow.path} />
                    <input type="hidden" name="inputs" value={payload} />
                    {disabled && disabledReason && <p className="font-mono text-xs text-kiln-dim">{disabledReason}</p>}
                    <Button type="submit" processing={processing} disabled={disabled} className="px-4 py-1.5 text-xs">
                        Run
                    </Button>
                </>
            )}
        </Form>
    );
}
