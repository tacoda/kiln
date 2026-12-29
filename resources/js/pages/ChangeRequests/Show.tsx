import { Form, Link } from '@inertiajs/react';

import { Cone, ConeState } from '../../components/cone';
import { Button } from '../../components/button';
import { FormField } from '../../components/form_field';
import { StatusBadge } from '../../components/status_badge';

type CheckStep = { id: number; name: string; status: string };

type Check = {
    id: number;
    branch: string;
    sha: string;
    status: string;
    steps: CheckStep[];
};

type ChangeRequest = {
    id: number;
    number: number;
    user_id: number;
    title: string;
    body: string | null;
    head_branch: string;
    base_branch: string;
    state: string;
    merge_commit_sha: string | null;
};

type Issue = {
    id: number;
    number: number;
    title: string;
    state: string;
};

type Comment = { id: number; body: string; author?: { name: string } | null };

type AgentRun = {
    id: number;
    prompt: string;
    status: string;
    user?: { name: string } | null;
};

type JourneyEvent = {
    id: number;
    kind: string;
    summary: string;
    created_at: string;
    actor?: { name: string } | null;
};

type Approval = { id: number; user_id: number; sha: string | null; person: { name: string } };

type DiffComment = {
    id: number;
    path: string;
    line: number;
    body: string;
    user?: { name: string } | null;
};

type Props = {
    change_request: ChangeRequest;
    issue: Issue | null;
    discussion: Comment[];
    diff_comments: DiffComment[];
    agent_runs: AgentRun[];
    journey: JourneyEvent[];
    checks: Check[];
    has_ci: boolean;
    approvals: Approval[];
    can_write: boolean;
    can_approve: boolean;
    approval_current: boolean;
    review_required: boolean;
    review_reported: boolean;
};

const statusIcon = (status: string) => (status === 'succeeded' ? '✓' : status === 'failed' ? '✗' : '●');

const toConeState = (status: string): ConeState =>
    status === 'succeeded'
        ? 'succeeded'
        : status === 'failed'
          ? 'failed'
          : status === 'running'
            ? 'running'
            : 'pending';

const statusColor = (status: string) =>
    status === 'succeeded' ? 'text-kiln-success' : status === 'failed' ? 'text-kiln-danger' : 'text-ember-bright';

export default function Show({
    change_request,
    issue,
    discussion,
    diff_comments,
    agent_runs,
    journey,
    checks,
    has_ci,
    approvals,
    can_write,
    can_approve,
    approval_current,
    review_required,
    review_reported,
}: Props) {
    const latest = checks[0];

    // The decision reads its evidence: a passing firing, and — when the
    // workflow declares a review — a review that reported.
    const firingPassed = latest?.status === 'succeeded';
    const reviewClear = !review_required || review_reported || approval_current;
    const landable = has_ci && firingPassed && reviewClear;
    const evidence = !latest
        ? 'no firing yet'
        : `firing #${latest.id} ${latest.status} · ${
              review_required
                  ? review_reported || approval_current
                      ? 'review satisfied'
                      : 'review pending'
                  : 'no review declared'
          }${approvals.length > 0 ? ` · ${approvals.length} approved` : ''}`;

    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="text-xl text-kiln-text">
                #{change_request.number} {change_request.title}
                <span className="ml-3 align-middle">
                    <StatusBadge status={change_request.state} />
                </span>
            </h1>
            <p className="mt-2 font-mono text-xs text-kiln-muted">
                {change_request.head_branch} → {change_request.base_branch}
            </p>
            {change_request.body && (
                <p className="mt-3 whitespace-pre-wrap text-sm text-kiln-dim">{change_request.body}</p>
            )}
            {issue && (
                <p className="mt-3 font-mono text-xs text-kiln-muted">
                    from issue{' '}
                    <Link href={`/issues/${issue.id}`} className="text-ember-bright hover:text-ember-bright">
                        #{issue.number} {issue.title}
                    </Link>
                </p>
            )}
            {change_request.merge_commit_sha && (
                <p className="mt-3 font-mono text-xs text-kiln-success">
                    landed as {change_request.merge_commit_sha.slice(0, 7)}
                </p>
            )}

            {!has_ci && change_request.state === 'open' && (
                <div className="mt-6 rounded-lg border border-ember/50 bg-ember/10 p-4">
                    <p className="font-mono text-xs text-ember-bright">risk: no CI/CD setup</p>
                    <p className="mt-1 text-sm text-kiln-dim">
                        This repository declares no build commands, so nothing fires on{' '}
                        <span className="font-mono">{change_request.head_branch}</span> and this change request cannot
                        land. Add build commands to the repository first.
                    </p>
                </div>
            )}

            <section className="mt-8 rounded-lg border border-kiln-border">
                <header className="border-b border-kiln-border px-4 py-2">
                    <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">checks</h2>
                </header>
                <div className="divide-y divide-kiln-border">
                    {checks.map((check) => (
                        <div key={check.id} className="px-4 py-3">
                            <div className="flex items-center justify-between">
                                <Link
                                    href={`/builds/${check.id}`}
                                    className="font-mono text-xs text-kiln-dim hover:text-ember-bright"
                                >
                                    firing #{check.id} @ {check.sha.slice(0, 7)}
                                </Link>
                                <span className="flex items-center gap-2">
                                    <Cone state={toConeState(check.status)} label={`firing ${check.status}`} />
                                    <span className={`font-mono text-xs ${statusColor(check.status)}`}>
                                        {check.status}
                                    </span>
                                </span>
                            </div>
                            <ul className="mt-2 space-y-1">
                                {check.steps.map((step) => (
                                    <li key={step.id} className="flex items-center gap-2 font-mono text-xs">
                                        <span className={statusColor(step.status)}>
                                            <Cone
                                                state={toConeState(step.status)}
                                                label={`step ${step.status}`}
                                                className="h-4 w-4"
                                            />
                                        </span>
                                        <span className="text-kiln-dim">{step.name}</span>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    ))}
                    {checks.length === 0 && (
                        <p className="px-4 py-3 text-sm text-kiln-muted">
                            No firings yet — push to {change_request.head_branch}.
                        </p>
                    )}
                </div>
            </section>

            <section className="mt-8">
                <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">discussion</h2>
                <div className="mt-3 space-y-4">
                    {discussion.map((comment) => (
                        <div key={comment.id} className="rounded-lg border border-kiln-border p-4">
                            <p className="font-mono text-xs text-kiln-muted">{comment.author?.name ?? 'unknown'}</p>
                            <p className="mt-2 whitespace-pre-wrap text-sm text-kiln-dim">{comment.body}</p>
                        </div>
                    ))}
                    {discussion.length === 0 && diff_comments.length === 0 && (
                        <p className="text-sm text-kiln-muted">
                            No discussion yet — say something, or hand off to an agent.
                        </p>
                    )}
                    {diff_comments.length > 0 && (
                        <div className="rounded-lg border border-kiln-border p-4">
                            <p className="font-mono text-xs text-kiln-muted">on the diff</p>
                            <ul className="mt-2 space-y-2">
                                {diff_comments.map((comment) => (
                                    <li key={comment.id} className="text-sm">
                                        <Link
                                            href={`/change-requests/${change_request.id}/diff`}
                                            className="font-mono text-xs text-ember-bright hover:underline"
                                        >
                                            {comment.path}:{comment.line}
                                        </Link>
                                        <span className="ml-2 font-mono text-xs text-kiln-muted">
                                            {comment.user?.name ?? 'unknown'}
                                        </span>
                                        <p className="mt-1 whitespace-pre-wrap text-xs text-kiln-dim">{comment.body}</p>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    )}
                </div>

                {can_write && (
                    <Form
                        action={`/change-requests/${change_request.id}/comments`}
                        method="post"
                        className="mt-6 space-y-2"
                    >
                        {({ processing }) => (
                            <>
                                <FormField
                                    as="textarea"
                                    name="body"
                                    label="Add a comment"
                                    rows={3}
                                    placeholder="Add a comment"
                                />
                                <Button type="submit" processing={processing} className="px-4 py-1.5 text-xs">
                                    Comment
                                </Button>
                            </>
                        )}
                    </Form>
                )}
            </section>

            <section className="mt-8">
                <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">approvals</h2>
                {approvals.length > 0 ? (
                    <ul className="space-y-1">
                        {approvals.map((approval) => (
                            <li key={approval.id} className="text-sm text-kiln-dim">
                                ✓ {approval.person.name} approved
                                {approval.sha ? ` at ${approval.sha.slice(0, 7)}` : ''}
                                {latest && approval.sha !== latest.sha ? (
                                    <span className="ml-2 font-mono text-xs text-ember-bright">stale</span>
                                ) : null}
                            </li>
                        ))}
                    </ul>
                ) : (
                    <p className="text-sm text-kiln-muted">Nobody has approved yet.</p>
                )}
                {change_request.state === 'open' && can_approve && (
                    <Form action={`/change-requests/${change_request.id}/approvals`} method="post" className="mt-3">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md border border-kiln-success/40 px-4 py-1.5 text-xs font-medium text-kiln-success hover:bg-kiln-success/10 disabled:opacity-50"
                            >
                                I read the case file — approve
                            </button>
                        )}
                    </Form>
                )}
            </section>

            <section className="mt-8">
                <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">agents</h2>
                <p className="mb-2">
                    <Link
                        href={`/change-requests/${change_request.id}/files`}
                        className="font-mono text-xs text-ember-bright hover:underline"
                    >
                        open the worktree →
                    </Link>{' '}
                    <Link
                        href={`/change-requests/${change_request.id}/diff`}
                        className="font-mono text-xs text-ember-bright hover:underline"
                    >
                        the diff →
                    </Link>
                </p>
                <div className="mt-3 space-y-2">
                    {agent_runs.map((run) => (
                        <div
                            key={run.id}
                            className="flex items-center justify-between rounded-lg border border-kiln-border px-4 py-2"
                        >
                            <Link
                                href={`/agent-runs/${run.id}`}
                                className="text-sm text-ember-bright hover:text-ember-bright"
                            >
                                agent run #{run.id} · {run.user?.name ?? 'unknown'}
                            </Link>
                            <span className={`font-mono text-xs ${statusColor(run.status)}`}>
                                {statusIcon(run.status)} {run.status}
                            </span>
                        </div>
                    ))}
                    {agent_runs.length === 0 && <p className="text-sm text-kiln-muted">No agent runs yet.</p>}
                </div>

                {change_request.state === 'open' && can_write && (
                    <Form
                        action={`/change-requests/${change_request.id}/agent-runs`}
                        method="post"
                        className="mt-4 space-y-2"
                    >
                        {({ processing }) => (
                            <>
                                <FormField
                                    as="textarea"
                                    name="prompt"
                                    label="Hand off to an agent"
                                    rows={3}
                                    placeholder="Hand off to an agent — it works in this request's worktree"
                                />
                                <Button type="submit" processing={processing} className="px-4 py-1.5 text-xs">
                                    Hand off to an agent
                                </Button>
                            </>
                        )}
                    </Form>
                )}
            </section>

            <section className="mt-8">
                <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">journey</h2>
                <ol className="mt-3 space-y-1 border-l border-kiln-border pl-5">
                    {journey.map((event) => (
                        <li key={event.id} className="relative py-1">
                            <span className="absolute -left-[23px] top-3 h-1.5 w-1.5 rounded-full bg-ember" />
                            <p className="font-mono text-xs text-kiln-dim">
                                {event.kind} — {event.summary}
                            </p>
                        </li>
                    ))}
                </ol>
            </section>

            {change_request.state === 'open' && can_write && (
                <Form action={`/change-requests/${change_request.id}/rebases`} method="post" className="mt-8">
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md border border-kiln-border-bright px-4 py-1.5 font-mono text-xs text-kiln-dim hover:border-ember disabled:opacity-50"
                        >
                            the trunk moved? rebase onto it
                        </button>
                    )}
                </Form>
            )}

            {change_request.state === 'open' && can_write && (
                <Form action={`/change-requests/${change_request.id}/closes`} method="post" className="mt-8">
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            onClick={(event) => {
                                if (!confirm('Close this change request and remove its worktree and branch?')) {
                                    event.preventDefault();
                                }
                            }}
                            className="rounded-md border border-kiln-danger/50 px-4 py-1.5 font-mono text-xs text-kiln-danger hover:border-kiln-danger/70 disabled:opacity-50"
                        >
                            close without landing
                        </button>
                    )}
                </Form>
            )}

            {change_request.state === 'open' && can_write && (
                <Form action={`/change-requests/${change_request.id}/lands`} method="post" className="mt-8">
                    {({ processing }) => (
                        <>
                            <p className="mb-3 font-mono text-xs text-kiln-muted">evidence: {evidence}</p>
                            <button
                                type="submit"
                                disabled={processing || !landable}
                                title={
                                    landable
                                        ? 'Fast-forward the trunk onto the passing commits'
                                        : review_required && !review_reported
                                          ? 'Landable once the declared review reported'
                                          : 'Landable once the latest firing passed'
                                }
                                className="rounded-md bg-kiln-success px-4 py-2 text-sm font-medium text-kiln-bg hover:bg-kiln-success disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                Land on the trunk
                            </button>
                        </>
                    )}
                </Form>
            )}
        </div>
    );
}
