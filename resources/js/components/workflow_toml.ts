// The workflow builder's pure model: a parsed workflow file (serialized by
// the server) maps to form state and back to TOML. The server re-parses every
// submitted TOML strictly, so a generation bug can never persist silently.

export type TriggerName = 'push' | 'change_request' | 'manual' | 'schedule';
export type InputType = 'string' | 'number' | 'boolean' | 'choice';
export type StepKind = 'run' | 'agent' | 'person';
export type PersonRole = 'read' | 'write' | 'admin';

export type TriggerRow = { name: TriggerName; branches: string; cron: string };

export type InputRow = {
    name: string;
    type: InputType;
    required: boolean;
    default: string;
    choices: string;
    description: string;
};

export type StepRow = {
    kind: StepKind;
    value: string;
    required: boolean;
    model: string;
    file: boolean;
    role: PersonRole;
};

export type JobRow = {
    key: string;
    needs: string;
    environment: string;
    environmentVars: string;
    outputs: string;
    artifacts: string;
    timeoutMinutes: string;
    steps: StepRow[];
};

export type ReviewRow = { enabled: boolean; approvals: string; agent: '' | 'true' | 'false' };

export type FormState = {
    name: string;
    concurrency: string;
    triggers: TriggerRow[];
    inputs: InputRow[];
    review: ReviewRow;
    jobs: JobRow[];
};

export const slug = (value: string) =>
    value
        .toLowerCase()
        .trim()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '') || 'workflow';

const quote = (value: string) => JSON.stringify(value);

// A TOML bare key: letters, digits, underscores, dashes.
const bareKey = (key: string) => /^[A-Za-z0-9_-]+$/.test(key);

const tableKey = (key: string) => (bareKey(key) ? key : quote(key));

const splitList = (value: string) =>
    value
        .split(',')
        .map((item) => item.trim())
        .filter(Boolean);

const defaultText = (value: unknown): string => {
    if (value == null) return '';
    if (typeof value === 'string') return value;
    if (typeof value === 'number' || typeof value === 'boolean') return String(value);
    return JSON.stringify(value);
};

const newStep = (): StepRow => ({ kind: 'run', value: '', required: false, model: '', file: false, role: 'write' });

const stepFromModel = (step: {
    run?: string | null;
    uses?: string | null;
    with?: Record<string, unknown>;
    required?: boolean;
}): StepRow => {
    const withArgs = step.with ?? {};

    if (step.run != null) {
        return { ...newStep(), kind: 'run', value: step.run, required: step.required === true };
    }

    if (step.uses === 'kiln/agent') {
        return {
            ...newStep(),
            kind: 'agent',
            value: typeof withArgs.prompt === 'string' ? withArgs.prompt : '',
            required: step.required === true,
            model: typeof withArgs.model === 'string' ? withArgs.model : '',
            file: withArgs.file === true,
        };
    }

    return {
        ...newStep(),
        kind: 'person',
        value: typeof withArgs.message === 'string' ? withArgs.message : '',
        role:
            withArgs.role === 'read' || withArgs.role === 'write' || withArgs.role === 'admin'
                ? withArgs.role
                : 'write',
    };
};

type Model = {
    name?: string | null;
    concurrency?: string | null;
    on?: unknown;
    inputs?: Record<
        string,
        { type?: string; required?: boolean; default?: unknown; choices?: string[] | null; description?: string | null }
    >;
    jobs?: Record<
        string,
        {
            needs?: string[];
            environment?: string | null;
            environment_vars?: string | null;
            outputs?: Record<string, string>;
            artifacts?: string[];
            timeout_minutes?: number | null;
            steps?: { run?: string | null; uses?: string | null; with?: Record<string, unknown>; required?: boolean }[];
        }
    >;
    review?: { approvals?: number | null; agent?: boolean | null } | null;
};

/// The parsed workflow file, as the server serializes it, mapped to form rows.
export const formFromModel = (model: Model, fallbackName: string): FormState => {
    const triggers: TriggerRow[] = [];

    const on = model.on;

    if (typeof on === 'string') {
        triggers.push({ name: on as TriggerName, branches: '', cron: '' });
    } else if (Array.isArray(on)) {
        for (const name of on) triggers.push({ name: name as TriggerName, branches: '', cron: '' });
    } else if (on != null && typeof on === 'object') {
        for (const [name, options] of Object.entries(
            on as Record<string, { branches?: string[] | null; cron?: string | null }>,
        )) {
            triggers.push({
                name: name as TriggerName,
                branches: (options.branches ?? []).join(', '),
                cron: options.cron ?? '',
            });
        }
    }

    const inputs: InputRow[] = Object.entries(model.inputs ?? {}).map(([name, input]) => ({
        name,
        type: (['string', 'number', 'boolean', 'choice'].includes(input.type ?? '')
            ? input.type
            : 'string') as InputType,
        required: input.required === true,
        default: defaultText(input.default),
        choices: (input.choices ?? []).join(', '),
        description: input.description ?? '',
    }));

    const review: ReviewRow = model.review
        ? {
              enabled: true,
              approvals: model.review.approvals != null ? String(model.review.approvals) : '',
              agent: model.review.agent == null ? '' : model.review.agent ? 'true' : 'false',
          }
        : { enabled: false, approvals: '', agent: '' };

    const jobs: JobRow[] = Object.entries(model.jobs ?? {}).map(([key, job]) => ({
        key,
        needs: (job.needs ?? []).join(', '),
        environment: job.environment ?? '',
        environmentVars: job.environment_vars ?? '',
        outputs: Object.entries(job.outputs ?? {})
            .map(([name, path]) => `${name}=${path}`)
            .join('\n'),
        artifacts: (job.artifacts ?? []).join('\n'),
        timeoutMinutes: job.timeout_minutes != null ? String(job.timeout_minutes) : '',
        steps: (job.steps ?? []).map(stepFromModel),
    }));

    return {
        name: model.name ?? fallbackName,
        concurrency: model.concurrency ?? '',
        triggers,
        inputs,
        review,
        jobs,
    };
};

export const emptyForm = (): FormState => ({
    name: 'CI',
    concurrency: '',
    triggers: [
        { name: 'push', branches: '', cron: '' },
        { name: 'change_request', branches: '', cron: '' },
    ],
    inputs: [],
    review: { enabled: false, approvals: '', agent: '' },
    jobs: [
        {
            key: 'build',
            needs: '',
            environment: '',
            environmentVars: '',
            outputs: '',
            artifacts: '',
            timeoutMinutes: '',
            steps: [newStep()],
        },
    ],
});

const stepLine = (step: StepRow) => {
    if (step.kind === 'run') {
        return `        { run = ${quote(step.value)} },`;
    }

    if (step.kind === 'agent') {
        const withArgs = [`prompt = ${quote(step.value)}`];

        if (step.model.trim()) withArgs.push(`model = ${quote(step.model.trim())}`);
        if (step.file) withArgs.push('file = true');

        const required = step.required ? ', required = true' : '';

        return `        { uses = "kiln/agent", with = { ${withArgs.join(', ')} } }${required},`;
    }

    return `        { uses = "kiln/person", with = { message = ${quote(step.value)}, role = ${quote(step.role)} } },`;
};

const defaultLine = (input: InputRow): string | null => {
    const text = input.default.trim();

    if (!text) return null;

    switch (input.type) {
        case 'number':
            return /^[-+]?[0-9]+(\.[0-9]+)?$/.test(text) ? `default = ${text}` : `default = ${quote(text)}`;
        case 'boolean':
            return text === 'true' || text === 'false' ? `default = ${text}` : `default = ${quote(text)}`;
        default:
            return `default = ${quote(text)}`;
    }
};

/// The form state rendered back to the TOML that lands in the change
/// request. Semantically equal to the parsed file the form was prefilled
/// from; the server parses it strictly before anything is written.
export const tomlFromForm = (form: FormState): string => {
    const lines: string[] = [`name = ${quote(form.name.trim() || 'workflow')}`, ''];

    if (form.concurrency.trim()) {
        lines.push(`concurrency = ${quote(form.concurrency.trim())}`);
    }

    const triggers = form.triggers.filter((trigger) => trigger.name);
    const withOptions = triggers.filter((trigger) => trigger.branches.trim() || trigger.cron.trim());

    if (withOptions.length > 0) {
        const entries = triggers.map((trigger) => {
            const options: string[] = [];

            const branches = splitList(trigger.branches);
            if (branches.length > 0) options.push(`branches = [${branches.map(quote).join(', ')}]`);

            if (trigger.cron.trim()) options.push(`cron = ${quote(trigger.cron.trim())}`);

            return options.length > 0 ? `${trigger.name} = { ${options.join(', ')} }` : `${trigger.name} = {}`;
        });

        lines.push(`on = { ${entries.join(', ')} }`);
    } else if (triggers.length > 0) {
        lines.push(`on = [${triggers.map((trigger) => quote(trigger.name)).join(', ')}]`);
    } else {
        lines.push('on = []');
    }

    for (const input of form.inputs) {
        const name = input.name.trim();

        if (!name) continue;

        lines.push('', `[inputs.${tableKey(name)}]`, `type = ${quote(input.type)}`);

        if (input.required) lines.push('required = true');

        const defaultLineText = defaultLine(input);
        if (defaultLineText) lines.push(defaultLineText);

        if (input.type === 'choice') {
            const choices = splitList(input.choices);
            if (choices.length > 0) lines.push(`choices = [${choices.map(quote).join(', ')}]`);
        }

        if (input.description.trim()) lines.push(`description = ${quote(input.description.trim())}`);
    }

    if (form.review.enabled) {
        lines.push('', '[review]');

        if (/^[0-9]+$/.test(form.review.approvals.trim())) {
            lines.push(`approvals = ${form.review.approvals.trim()}`);
        }

        if (form.review.agent === 'true' || form.review.agent === 'false') {
            lines.push(`agent = ${form.review.agent}`);
        }
    }

    for (const job of form.jobs) {
        const key = job.key.trim();

        if (!key) continue;

        lines.push('', `[jobs.${tableKey(key)}]`);

        const needs = splitList(job.needs).map(slug);
        if (needs.length > 0) lines.push(`needs = [${needs.map(quote).join(', ')}]`);

        if (job.environment.trim()) lines.push(`environment = ${quote(job.environment.trim())}`);
        if (job.environmentVars.trim()) lines.push(`environment_vars = ${quote(job.environmentVars.trim())}`);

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

        if (artifacts.length > 0) lines.push(`artifacts = [${artifacts.map(quote).join(', ')}]`);

        if (/^[0-9]+$/.test(job.timeoutMinutes.trim()) && Number(job.timeoutMinutes) > 0) {
            lines.push(`timeout_minutes = ${Number(job.timeoutMinutes)}`);
        }

        const steps = job.steps.filter((step) => step.value.trim().length > 0);

        if (steps.length > 0) {
            lines.push('steps = [');
            for (const step of steps) lines.push(stepLine(step));
            lines.push(']');
        }
    }

    return lines.join('\n') + '\n';
};
