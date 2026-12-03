import { useEcho } from '@laravel/echo-react';
import { Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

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
    session_lines: SessionLine[];
};

const statusColor = (status: string) =>
    status === 'succeeded' ? 'text-emerald-400' : status === 'failed' ? 'text-red-400' : 'text-amber-300';

export default function Show({ agent_run }: { agent_run: AgentRun }) {
    const [lines, setLines] = useState<SessionLine[]>(agent_run.session_lines);

    useEffect(() => {
        setLines(agent_run.session_lines);
    }, [agent_run]);

    useEcho<{ role: string; content: string }>(`agent-runs.${agent_run.id}`, '.session.appended', (event) => {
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

    return (
        <main className="mx-auto min-h-screen max-w-5xl bg-zinc-950 px-6 py-10 text-zinc-200">
            <Link href="/" className="font-mono text-xs text-zinc-500 hover:text-zinc-300">
                ← kiln
            </Link>
            <h1 className="mt-2 font-mono text-xl text-amber-400">
                {agent_run.repository.name} · agent run #{agent_run.id}
            </h1>
            <p className="mt-1 font-mono text-xs text-zinc-500">
                {agent_run.user.name} · {agent_run.provider}/{agent_run.model} ·{' '}
                <span className={statusColor(agent_run.status)}>{agent_run.status}</span>
            </p>
            <p className="mt-3 rounded-md border border-zinc-800 bg-zinc-900 p-3 text-sm text-zinc-300">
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
                        <section key={line.id} className="rounded-lg border border-zinc-800">
                            <header className="flex items-center justify-between border-b border-zinc-800 px-4 py-2">
                                <span className="font-mono text-xs text-zinc-400">
                                    {line.role === 'tool' ? 'tool results' : 'assistant'}
                                </span>
                                <span className="font-mono text-xs text-zinc-600">#{line.sequence}</span>
                            </header>
                            <div className="space-y-2 px-4 py-3 font-mono text-xs text-zinc-300">
                                {blocks.map((block, index) =>
                                    block.type === 'text' ? (
                                        <p key={index} className="whitespace-pre-wrap">
                                            {block.text}
                                        </p>
                                    ) : block.type === 'tool_use' ? (
                                        <p key={index} className="text-amber-300">
                                            → calls {block.name}
                                        </p>
                                    ) : (
                                        <pre className="max-h-64 overflow-auto whitespace-pre-wrap text-zinc-400">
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
                <section className="mt-6 rounded-lg border border-emerald-900 bg-emerald-950/30 p-4">
                    <h2 className="mb-2 font-mono text-xs text-emerald-400">result</h2>
                    <p className="whitespace-pre-wrap text-sm text-zinc-200">{agent_run.result}</p>
                </section>
            )}
        </main>
    );
}
