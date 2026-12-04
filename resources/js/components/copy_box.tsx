import { useState } from 'react';

/// A copyable clone box.
export function CopyBox({ label, value }: { label: string; value: string }) {
    const [copied, setCopied] = useState(false);

    const copy = async () => {
        await navigator.clipboard.writeText(value);
        setCopied(true);
        setTimeout(() => setCopied(false), 1500);
    };

    return (
        <div>
            <p className="mb-1 font-mono text-xs uppercase tracking-wider text-zinc-500">{label}</p>
            <div className="flex items-center gap-2 rounded-md border border-zinc-800 bg-zinc-900 px-3 py-2">
                <code className="flex-1 overflow-x-auto whitespace-nowrap font-mono text-xs text-zinc-300">
                    {value}
                </code>
                <button
                    type="button"
                    onClick={copy}
                    className="rounded border border-zinc-700 px-2 py-1 font-mono text-xs text-zinc-400 hover:border-amber-600 hover:text-amber-300"
                >
                    {copied ? 'copied' : 'copy'}
                </button>
            </div>
        </div>
    );
}
