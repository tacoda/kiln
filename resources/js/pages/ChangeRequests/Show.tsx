import { Form, Link, usePage } from '@inertiajs/react';

import type { SharedProps } from '../../types';
import { ChangeRequestTabs } from '../../components/change_request_tabs';
import { Cone, ConeState } from '../../components/cone';
import { Button } from '../../components/button';
import { ConfirmForm } from '../../components/confirm_form';
import { FormField } from '../../components/form_field';
import { kindLabel } from '../../components/kind_labels';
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

type Repository = { id: number; name: string };
type Author = { name: string };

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

type Approval = {
    id: number;
    user_id: number;
    sha: string | null;
    decision: 'approved' | 'changes_requested';
    note: string | null;
    person: { name: string };
};

/// The explicit [review] policy the branch's workflow declares, as the page
/// shows it; null when no workflow file declares a table.
type ReviewPolicy = { approvals: number; agent: boolean } | null;

/// One named reviewer's request with its derived state at the current tip.
type ReviewRequest = {
    id: number;
    sha: string | null;
    state: 'requested' | 'approved' | 'changes_requested' | 'stale';
    reviewer: { id: number; name: string };
    requested_by: { id: number; name: string };
};

/// One write-capable member a review can be requested from.
type WriteMember = { id: number; name: string };

type Commit = { sha: string; subject: string; author: string; email: string; date: string };

type DiffComment = {
    id: number;
    path: string;
    line: number;
    body: string;
    user?: { name: string } | null;
};

type Props = {
    change_request: ChangeRequest;
    repository: Repository;
    author: Author;
    issue: Issue | null;
    discussion: Comment[];
    diff_comments: DiffComment[];
    agent_runs: AgentRun[];
    journey: JourneyEvent[];
    checks: Check[];
    commits: Commit[];
    has_ci: boolean;
    approvals: Approval[];
    review_policy: ReviewPolicy;
    review_requests: ReviewRequest[];
    landing_blockers: string[];
    write_members: WriteMember[];
    can_write: boolean;
    can_approve: boolean;
    can_decide: boolean;
    can_request_review: boolean;
    approval_current: boolean;
    review_required: boolean;
    review_reported: boolean;
    rebasing: boolean;
    conflicts: string[];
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

/// One primary action in the action bar. When `reason` is set the button is
/// disabled and the reason is visible text next to it, never a tooltip.
function Action({ label, reason, form }: { label: string; reason: string | null; form?: React.ReactNode }) {
    if (reason === null && form) return <>{form}</>;

    return (
        <span className="flex items-center gap-2">
            <button
                type="button"
                disabled
                className="rounded-md border border-kiln-border-bright px-3 py-1.5 font-mono text-xs text-kiln-muted opacity-50"
            >
                {label}
            </button>
            {reason && <span className="font-mono text-[10px] text-kiln-muted">{reason}</span>}
        </span>
    );
}

export default function Show({
    change_request,
    repository,
    author,
    issue,
    discussion,
    diff_comments,
    agent_runs,
    journey,
    checks,
    commits,
    has_ci,
    approvals,
    review_policy,
    review_requests,
    landing_blockers,
    write_members,
    can_write,
    can_approve,
    can_decide,
    can_request_review,
    approval_current,
    review_required,
    review_reported,
    rebasing,
    conflicts,
}: Props) {
    // Overview and Runs share this page; the rest are their own routes. The
    // tab lives in the URL, so it is linkable and survives reload/back/forward.
    const page = usePage<SharedProps>();
    const pageUrl = page.url;
    const myId = page.props.auth.user?.id;
    const tab = new URLSearchParams(pageUrl.split('?')[1] ?? '').get('tab') === 'runs' ? 'runs' : 'overview';

    const latest = checks[0];
    const open = change_request.state === 'open';

    // The decision reads its evidence: a passing run, and — the server has
    // already read the review state at the tip — no landing blockers. The
    // blockers prop is the server-side truth; when it is empty the old
    // reviewClear text still explains the evidence line.
    const runPassed = latest?.status === 'succeeded';
    const reviewClear = !review_required || review_reported || approval_current;
    const landable = has_ci && runPassed && landing_blockers.length === 0;

    const evidence = !latest
        ? 'no run yet'
        : `run #${latest.id} ${latest.status} · ${
              review_required
                  ? review_reported || approval_current
                      ? 'review satisfied'
                      : 'review pending'
                  : 'no review declared'
          }${approvals.length > 0 ? ` · ${approvals.length} approved` : ''}`;

    const landReason = !open
        ? null
        : !has_ci
          ? 'no CI/CD on this repository'
          : !runPassed
            ? latest
                ? `run #${latest.id} ${latest.status}`
                : 'no run yet — commit in the worktree'
            : !reviewClear
              ? 'review pending'
              : null;

    const approveReason = !open
        ? null
        : !can_write
          ? 'read-only'
          : can_approve
            ? null
            : 'author cannot approve their own change, or the run already passed and you approved';

    const writeReason = !open ? null : can_write ? null : 'read-only';

    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="break-words text-xl text-kiln-text">
                #{change_request.number} {change_request.title}
                <span className="ml-3 align-middle">
                    <StatusBadge status={change_request.state} />
                </span>
            </h1>
            <p className="mt-2 break-words font-mono text-xs text-kiln-muted">
                by {author.name} ·{' '}
                <Link href={`/repositories/${repository.id}`} className="text-ember-bright hover:underline">
                    {repository.name}
                </Link>{' '}
                · {change_request.base_branch} ← {change_request.head_branch} ·{' '}
                <Link
                    href={`/repositories/${repository.id}/history`}
                    className="text-kiln-muted hover:text-ember-bright"
                >
                    history
                </Link>
            </p>
            {issue && (
                <p className="mt-1 font-mono text-xs text-kiln-muted">
                    from issue{' '}
                    <Link href={`/issues/${issue.id}`} className="text-ember-bright hover:underline">
                        #{issue.number} {issue.title}
                    </Link>
                </p>
            )}
            {change_request.merge_commit_sha && (
                <p className="mt-1 font-mono text-xs text-kiln-success">
                    landed as {change_request.merge_commit_sha.slice(0, 7)}
                </p>
            )}

            <ChangeRequestTabs changeRequestId={change_request.id} active={tab === 'runs' ? 'runs' : 'overview'} />

            {rebasing && (
                <section
                    className="mt-4 rounded-lg border border-ember/40 bg-kiln-surface p-4"
                    role="status"
                    aria-live="polite"
                >
                    <h2 className="font-mono text-xs uppercase tracking-wider text-ember-bright">rebase in progress</h2>
                    <p className="mt-1 text-sm text-kiln-dim">
                        The rebase onto {change_request.base_branch} is waiting on {conflicts.length} conflicted{' '}
                        {conflicts.length === 1 ? 'file' : 'files'}
                        {conflicts.length > 0 && (
                            <span className="break-all font-mono text-xs text-ember-bright">
                                : {conflicts.join(', ')}
                            </span>
                        )}
                        .
                    </p>
                    <Link
                        href={`/change-requests/${change_request.id}/files`}
                        className="mt-2 inline-block rounded-md border border-kiln-border-bright px-3 py-1.5 font-mono text-xs text-kiln-dim hover:border-ember hover:text-ember-bright"
                    >
                        settle the conflicts in the files tab →
                    </Link>
                </section>
            )}

            {open && (
                <div className="mt-4 flex flex-wrap items-center gap-x-4 gap-y-2 rounded-lg border border-kiln-border bg-kiln-surface/60 px-3 py-2">
                    <Action
                        label="Approve"
                        reason={approveReason}
                        form={
                            open && can_approve ? (
                                <Form action={`/change-requests/${change_request.id}/approvals`} method="post">
                                    {({ processing }) => (
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            aria-busy={processing || undefined}
                                            className="rounded-md border border-kiln-success/40 px-3 py-1.5 text-xs font-medium text-kiln-success hover:bg-kiln-success/10 disabled:opacity-50"
                                        >
                                            Approve
                                            {processing && (
                                                <span aria-hidden="true" className="animate-pulse">
                                                    …
                                                </span>
                                            )}
                                        </button>
                                    )}
                                </Form>
                            ) : undefined
                        }
                    />
                    <Action
                        label="Land"
                        reason={landing_blockers.length > 0 ? landing_blockers.join(' · ') : landReason}
                        form={
                            open && can_write ? (
                                <Form action={`/change-requests/${change_request.id}/lands`} method="post">
                                    {({ processing }) => (
                                        <button
                                            type="submit"
                                            disabled={processing || !landable}
                                            aria-busy={processing || undefined}
                                            className="rounded-md bg-kiln-success px-3 py-1.5 text-xs font-medium text-kiln-bg hover:bg-kiln-success disabled:cursor-not-allowed disabled:opacity-40"
                                        >
                                            Land on {change_request.base_branch}
                                            {processing && (
                                                <span aria-hidden="true" className="animate-pulse">
                                                    …
                                                </span>
                                            )}
                                        </button>
                                    )}
                                </Form>
                            ) : undefined
                        }
                    />
                    <Action
                        label="Rebase"
                        reason={
                            rebasing ? 'a rebase is already in progress' : (writeReason ?? (open ? null : 'closed'))
                        }
                        form={
                            open && can_write ? (
                                <Form action={`/change-requests/${change_request.id}/rebases`} method="post">
                                    {({ processing }) => (
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            aria-busy={processing || undefined}
                                            className="rounded-md border border-kiln-border-bright px-3 py-1.5 font-mono text-xs text-kiln-dim hover:border-ember disabled:opacity-50"
                                        >
                                            Rebase
                                            {processing && (
                                                <span aria-hidden="true" className="animate-pulse">
                                                    …
                                                </span>
                                            )}
                                        </button>
                                    )}
                                </Form>
                            ) : undefined
                        }
                    />
                    <Action
                        label="Dispatch agent"
                        reason={writeReason ?? (open ? null : 'closed')}
                        form={
                            open && can_write ? (
                                <Link
                                    href={`/change-requests/${change_request.id}?tab=overview#dispatch`}
                                    className="rounded-md border border-kiln-border-bright px-3 py-1.5 font-mono text-xs text-kiln-dim hover:border-ember"
                                >
                                    Dispatch agent
                                </Link>
                            ) : undefined
                        }
                    />
                    <Action
                        label="Console"
                        reason={null}
                        form={
                            <Link
                                href={`/change-requests/${change_request.id}/files`}
                                className="rounded-md border border-kiln-border-bright px-3 py-1.5 font-mono text-xs text-kiln-dim hover:border-ember"
                            >
                                Console
                            </Link>
                        }
                    />
                    <Action
                        label="Close"
                        reason={writeReason ?? (open ? null : 'closed')}
                        form={
                            open && can_write ? (
                                <ConfirmForm
                                    action={`/change-requests/${change_request.id}/closes`}
                                    title="Close this change request?"
                                    body="Closes the change request and removes its worktree. The branch stays on the record. This cannot be undone."
                                    confirmLabel="close it"
                                    label="Close"
                                    variant="danger"
                                    buttonClassName="rounded-md px-3 py-1.5 font-mono text-xs"
                                />
                            ) : undefined
                        }
                    />
                    <span className="ml-auto font-mono text-[10px] text-kiln-muted">evidence: {evidence}</span>
                </div>
            )}

            {open && landing_blockers.length > 0 && (
                <ul className="mt-2 space-y-1 rounded-lg border border-ember/50 bg-ember/10 px-3 py-2">
                    {landing_blockers.map((blocker) => (
                        <li key={blocker} className="font-mono text-xs text-ember-bright">
                            {blocker}
                        </li>
                    ))}
                </ul>
            )}

            {!has_ci && open && (
                <div className="mt-4 rounded-lg border border-ember/50 bg-ember/10 p-4">
                    <p className="font-mono text-xs text-ember-bright">risk: no CI/CD setup</p>
                    <p className="mt-1 text-sm text-kiln-dim">
                        This repository declares no build commands, so nothing runs on{' '}
                        <span className="font-mono">{change_request.head_branch}</span> and this change request cannot
                        land. Add build commands to the repository first.
                    </p>
                </div>
            )}

            {tab === 'overview' && (
                <>
                    {change_request.body && (
                        <section className="mt-6">
                            <p className="whitespace-pre-wrap text-sm text-kiln-dim">{change_request.body}</p>
                        </section>
                    )}

                    <section className="mt-6">
                        <h2 className="break-all font-mono text-xs uppercase tracking-wider text-kiln-muted">
                            commits ({change_request.base_branch}..{change_request.head_branch})
                        </h2>
                        {commits.length === 0 ? (
                            <p className="mt-2 font-mono text-xs text-kiln-muted">
                                No commits on {change_request.head_branch} beyond {change_request.base_branch} yet.
                            </p>
                        ) : (
                            <ul className="mt-2 space-y-1">
                                {commits.map((commit) => (
                                    <li
                                        key={commit.sha}
                                        className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm"
                                    >
                                        <Link
                                            href={`/repositories/${repository.id}/commit/${commit.sha}`}
                                            className="font-mono text-xs text-ember-bright hover:underline"
                                        >
                                            {commit.sha.slice(0, 7)}
                                        </Link>
                                        <span className="text-kiln-text">{commit.subject}</span>
                                        <span className="break-all font-mono text-xs text-kiln-muted">
                                            {commit.author}
                                        </span>
                                        <span className="break-all font-mono text-xs text-kiln-muted">
                                            {commit.email}
                                        </span>
                                        <span className="font-mono text-xs text-kiln-muted" title={commit.date}>
                                            {new Date(commit.date).toLocaleString()}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>

                    <section className="mt-6" id="review">
                        <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">evidence</h2>
                        <p className="mt-2 font-mono text-xs text-kiln-dim">{evidence}</p>
                        {review_policy && (
                            <p className="mt-2 font-mono text-xs text-kiln-dim">
                                review policy: approvals {review_policy.approvals} at the current tip
                                {review_policy.agent ? ' — an agent report on the passing firing may satisfy one' : ''}
                            </p>
                        )}
                        {review_requests.length > 0 && (
                            <ul className="mt-2 space-y-1">
                                {review_requests.map((request) => (
                                    <li
                                        key={request.id}
                                        className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-kiln-dim"
                                    >
                                        <span>
                                            {request.reviewer.name} —{' '}
                                            <span
                                                className={`font-mono text-xs ${
                                                    request.state === 'stale'
                                                        ? 'text-ember-bright'
                                                        : request.state === 'changes_requested'
                                                          ? 'text-kiln-danger'
                                                          : request.state === 'approved'
                                                            ? 'text-kiln-success'
                                                            : 'text-kiln-muted'
                                                }`}
                                            >
                                                {request.state}
                                            </span>
                                        </span>
                                        <span className="font-mono text-[10px] text-kiln-muted">
                                            requested by {request.requested_by.name}
                                        </span>
                                        {open &&
                                            can_request_review &&
                                            (request.requested_by.id === myId || request.reviewer.id === myId) && (
                                                <Form
                                                    action={`/change-requests/${change_request.id}/reviews/${request.id}`}
                                                    method="delete"
                                                >
                                                    {({ processing }) => (
                                                        <button
                                                            type="submit"
                                                            disabled={processing}
                                                            className="font-mono text-[10px] text-kiln-muted underline hover:text-kiln-danger disabled:opacity-50"
                                                        >
                                                            withdraw
                                                        </button>
                                                    )}
                                                </Form>
                                            )}
                                    </li>
                                ))}
                            </ul>
                        )}
                        {approvals.length > 0 ? (
                            <ul className="mt-2 space-y-1">
                                {approvals.map((approval) => (
                                    <li key={approval.id} className="text-sm text-kiln-dim">
                                        {approval.decision === 'changes_requested' ? (
                                            <>
                                                ✗ {approval.person.name} requested changes
                                                {approval.sha ? ` at ${approval.sha.slice(0, 7)}` : ''}: “
                                                {approval.note}”
                                            </>
                                        ) : (
                                            <>
                                                ✓ {approval.person.name} approved
                                                {approval.sha ? ` at ${approval.sha.slice(0, 7)}` : ''}
                                            </>
                                        )}
                                        {latest && approval.sha !== latest.sha ? (
                                            <span className="ml-2 font-mono text-xs text-ember-bright">stale</span>
                                        ) : null}
                                    </li>
                                ))}
                            </ul>
                        ) : (
                            <p className="mt-2 text-sm text-kiln-muted">Nobody has approved yet.</p>
                        )}

                        {open && can_request_review && write_members.length > 0 && (
                            <Form
                                action={`/change-requests/${change_request.id}/reviews`}
                                method="post"
                                className="mt-4 space-y-2"
                            >
                                {({ processing }) => (
                                    <>
                                        <FormField
                                            as="select"
                                            name="reviewer_ids[]"
                                            label="Request review from"
                                            multiple
                                            required
                                            size={Math.min(write_members.length, 6)}
                                            hint="Hold ctrl/cmd to name several write members; the author is never listed."
                                        >
                                            {write_members.map((member) => (
                                                <option key={member.id} value={member.id}>
                                                    {member.name}
                                                </option>
                                            ))}
                                        </FormField>
                                        <Button type="submit" processing={processing} className="px-4 py-1.5 text-xs">
                                            Request review
                                        </Button>
                                    </>
                                )}
                            </Form>
                        )}

                        {open && can_decide && (
                            <Form
                                action={`/change-requests/${change_request.id}/decisions`}
                                method="post"
                                className="mt-4 space-y-2"
                            >
                                {({ processing }) => (
                                    <>
                                        <input type="hidden" name="decision" value="changes_requested" />
                                        <FormField
                                            as="textarea"
                                            name="note"
                                            label="Request changes"
                                            rows={3}
                                            required
                                            placeholder="What must change before this can land at the current commit?"
                                        />
                                        <Button
                                            type="submit"
                                            processing={processing}
                                            variant="danger"
                                            className="px-4 py-1.5 text-xs"
                                        >
                                            Request changes
                                        </Button>
                                    </>
                                )}
                            </Form>
                        )}
                    </section>

                    <section className="mt-8">
                        <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">discussion</h2>
                        <div className="mt-3 space-y-4">
                            {discussion.map((comment) => (
                                <div key={comment.id} className="rounded-lg border border-kiln-border p-4">
                                    <p className="font-mono text-xs text-kiln-muted">
                                        {comment.author?.name ?? 'unknown'}
                                    </p>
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
                                                    className="break-all font-mono text-xs text-ember-bright hover:underline"
                                                >
                                                    {comment.path}:{comment.line}
                                                </Link>
                                                <span className="ml-2 font-mono text-xs text-kiln-muted">
                                                    {comment.user?.name ?? 'unknown'}
                                                </span>
                                                <p className="mt-1 whitespace-pre-wrap text-xs text-kiln-dim">
                                                    {comment.body}
                                                </p>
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

                    <section className="mt-8" id="dispatch">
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
                                    className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-kiln-border px-4 py-2"
                                >
                                    <Link
                                        href={`/agent-runs/${run.id}`}
                                        className="min-w-0 break-words text-sm text-ember-bright hover:text-ember-bright"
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

                        {open && can_write && (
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

                    <details className="mt-8">
                        <summary className="cursor-pointer font-mono text-xs uppercase tracking-wider text-kiln-muted">
                            history
                        </summary>
                        <ol className="mt-3 space-y-1 border-l border-kiln-border pl-5">
                            {journey.map((event) => (
                                <li key={event.id} className="relative py-1">
                                    <span className="absolute -left-[23px] top-3 h-1.5 w-1.5 rounded-full bg-ember" />
                                    <p className="font-mono text-xs text-kiln-dim">
                                        {kindLabel(event.kind)} — {event.summary}
                                        {event.actor?.name ? ` · ${event.actor.name}` : ''}
                                    </p>
                                </li>
                            ))}
                        </ol>
                    </details>
                </>
            )}

            {tab === 'runs' && (
                <section className="mt-6 rounded-lg border border-kiln-border">
                    <header className="border-b border-kiln-border px-4 py-2">
                        <h2 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">runs</h2>
                    </header>
                    <div className="divide-y divide-kiln-border">
                        {checks.map((check) => (
                            <div key={check.id} className="px-4 py-3">
                                <div className="flex flex-wrap items-center justify-between gap-2">
                                    <Link
                                        href={`/builds/${check.id}`}
                                        className="min-w-0 break-all font-mono text-xs text-kiln-dim hover:text-ember-bright"
                                    >
                                        run #{check.id} @ {check.sha.slice(0, 7)}
                                    </Link>
                                    <span className="flex items-center gap-2">
                                        <Cone state={toConeState(check.status)} label={`run ${check.status}`} />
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
                                No runs yet — commit in the worktree to fire checks.
                            </p>
                        )}
                    </div>
                </section>
            )}
        </div>
    );
}
