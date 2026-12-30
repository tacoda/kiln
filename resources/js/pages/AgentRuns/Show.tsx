import { useEcho } from '@laravel/echo-react';
import { Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { ConfirmForm } from '../../components/confirm_form';
import { StatusBadge } from '../../components/status_badge';

type SessionLine = { id: number; sequence: number; role: string; content: string };

type AgentRun = {
    id: number;
    provider: string;
    model: string;
    prompt: string;
    status: string;
    result: string | null;
    repository: { name: string };
    user: { name: string };
    build?: { id: number; branch: string } | null;
    change_request?: { id: number; number: number; title: string } | null;
    session_lines: SessionLine[];
};

export default function Show({ agent_run, can_write }: { agent_run?: AgentRun | null; can_write?: boolean }) {
    const runId = agent_run?.id ?? 0;
    const [lines, setLines] = useState<SessionLine[]>(agent_run?.session_lines ?? []);

    useEffect(() => {
        setLines(agent_run?.session_lines ?? []);
    }, [agent_run]);

    useEcho<{ role: string; content: string }>(`agent-runs.${runId}`, '.session.appended', (event) => {
        setLines((current) => {
            const line = {
                id: Date.now(),
                sequence: current.length + 1,
                role: event.role,
                content: event.content,
            };

            return [...current, line];
        });
    });

    if (!agent_run) {
        return (
            <div className="mx-auto max-w-3xl">
                <p className="font-mono text-xs text-kiln-muted">loading the session…</p>
            </div>
        );
    }

    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="mt-2 break-words font-mono text-xl text-ember-bright">
                {agent_run.repository.name} · agent run #{agent_run.id}
            </h1>
            <p className="mt-1 break-words font-mono text-xs text-kiln-muted">
                {agent_run.user.name} · {agent_run.provider}/{agent_run.model} ·{' '}
                <StatusBadge status={agent_run.status} />
                {agent_run.build && (
                    <>
                        {' · on '}
                        <Link href={`/builds/${agent_run.build.id}`} className="text-ember-bright hover:underline">
                            firing #{agent_run.build.id}
                        </Link>
                    </>
                )}
                {agent_run.change_request && (
                    <>
                        {' · on '}
                        <Link
                            href={`/change-requests/${agent_run.change_request.id}`}
                            className="text-ember-bright hover:underline"
                        >
                            change request #{agent_run.change_request.number}
                        </Link>
                    </>
                )}
            </p>
            {agent_run.status === 'running' && can_write && (
                <div className="mt-4">
                    <ConfirmForm
                        action={`/agent-runs/${agent_run.id}/cancels`}
                        title="Cancel this agent session?"
                        body="Stops the agent between its turns and tool calls, terminating any command it is running, and records the session as cancelled. This cannot be undone."
                        confirmLabel="cancel the session"
                        label="cancel the session"
                        variant="danger"
                        buttonClassName="rounded-md px-3 py-1.5 font-mono text-xs"
                    />
                </div>
            )}
            <p className="mt-3 break-words rounded-md border border-kiln-border bg-kiln-surface p-3 text-sm text-kiln-dim">
                {agent_run.prompt}
            </p>

            <div className="mt-6 space-y-3">
                {lines.map((line) => {
                    let blocks: Array<{ type: string; text?: string; name?: string }> = [];

                    try {
                        blocks = JSON.parse(line.content);
                    } catch {
                        blocks = [];
                    }

                    return (
                        <section
                            key={line.id}
                            className="overflow-hidden rounded-lg border border-kiln-border bg-kiln-surface/60"
                        >
                            <header className="flex flex-wrap items-center justify-between gap-2 border-b border-kiln-border px-4 py-2">
                                <span className="min-w-0 break-words font-mono text-xs text-kiln-dim">
                                    <span className="mr-2 text-ember">{line.role === 'tool' ? '>' : '$'}</span>
                                    {line.role === 'tool' ? 'tool results' : 'assistant'}
                                </span>
                                <span className="font-mono text-xs text-kiln-muted">#{line.sequence}</span>
                            </header>
                            <div className="space-y-2 px-4 py-3 font-mono text-xs text-kiln-dim">
                                {blocks.map((block, index) =>
                                    block.type === 'text' ? (
                                        <p key={index} className="whitespace-pre-wrap">
                                            {block.text}
                                        </p>
                                    ) : block.type === 'tool_use' ? (
                                        <p key={index} className="text-ember-bright">
                                            → calls {block.name}
                                        </p>
                                    ) : (
                                        <pre className="max-h-64 overflow-auto whitespace-pre-wrap text-kiln-dim">
                                            {JSON.stringify(block, null, 2)}
                                        </pre>
                                    ),
                                )}
                            </div>
                        </section>
                    );
                })}
            </div>

            {agent_run.result && (
                <section className="mt-6 rounded-lg border border-kiln-success/30 bg-kiln-success/10 p-4">
                    <h2 className="mb-2 font-mono text-xs text-kiln-success">result</h2>
                    <p className="whitespace-pre-wrap text-sm text-kiln-text">{agent_run.result}</p>
                </section>
            )}
        </div>
    );
}
