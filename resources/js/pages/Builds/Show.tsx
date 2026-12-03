import { useEcho } from '@laravel/echo-react';
import { Form, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

type Step = {
    id: number;
    name: string;
    status: string;
    output: string | null;
};

type Build = {
    id: number;
    branch: string;
    sha: string;
    status: string;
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

export default function Show({ build }: { build: Build }) {
    const [tail, setTail] = useState<Record<string, string>>({});

    // The build prop refreshes through the live prop on every step change, and
    // the server has already stored every log line, so the streamed tail only
    // needs to cover the gap until the next refresh.
    useEffect(() => {
        setTail({});
    }, [build]);

    useEcho<LogAppended>(`builds.${build.id}`, '.log.appended', (event) => {
        setTail((current) => ({
            ...current,
            [event.step]: (current[event.step] ?? '') + event.text,
        }));
    });

    return (
        <main className="mx-auto min-h-screen max-w-5xl bg-zinc-950 px-6 py-10 text-zinc-200">
            <Link href="/" className="font-mono text-xs text-zinc-500 hover:text-zinc-300">
                ← kiln
            </Link>
            <h1 className="mt-2 font-mono text-xl text-amber-400">
                {build.repository.name} · build #{build.id}
            </h1>
            <p className="mt-1 font-mono text-xs text-zinc-500">
                {build.branch} @ {build.sha.slice(0, 7)} ·{' '}
                <span className={statusColor(build.status)}>{build.status}</span>
            </p>

            <div className="mt-8 space-y-4">
                {build.steps.map((step) => (
                    <section key={step.id} className="rounded-lg border border-zinc-800">
                        <header className="flex items-center justify-between border-b border-zinc-800 px-4 py-2">
                            <span className="font-mono text-xs text-zinc-300">{step.name}</span>
                            <span className={`font-mono text-xs ${statusColor(step.status)}`}>{step.status}</span>
                        </header>
                        <pre className="max-h-96 overflow-auto px-4 py-3 font-mono text-xs whitespace-pre-wrap text-zinc-300">
                            {(step.output ?? '') + (tail[step.name] ?? '') || 'no output yet'}
                        </pre>
                    </section>
                ))}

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
        </main>
    );
}
