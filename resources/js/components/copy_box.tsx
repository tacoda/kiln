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
            <p className="mb-1 font-mono text-xs uppercase tracking-wider text-kiln-muted">{label}</p>
            <div className="flex items-center gap-2 rounded-md border border-kiln-border bg-kiln-surface px-3 py-2">
                <code className="flex-1 overflow-x-auto whitespace-nowrap font-mono text-xs text-kiln-text">
                    {value}
                </code>
                <button
                    type="button"
                    onClick={copy}
                    aria-label={`${copied ? 'Copied' : 'Copy'} ${label}`}
                    className="rounded border border-kiln-border-bright px-2 py-1 font-mono text-xs text-kiln-dim hover:border-ember hover:text-ember-bright"
                >
                    {copied ? 'copied' : 'copy'}
                </button>
            </div>
        </div>
    );
}
