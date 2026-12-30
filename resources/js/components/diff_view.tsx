import { ScrollX } from './scroll_x';

export type DiffLine = { kind: string; text: string; number: number | null };
export type DiffFile = { path: string; lines: DiffLine[] };

export const diffLineClass = (kind: string) =>
    kind === 'add'
        ? 'bg-kiln-success/10 text-kiln-success'
        : kind === 'del'
          ? 'bg-kiln-danger/10 text-kiln-danger'
          : kind === 'hunk' || kind === 'binary'
            ? 'text-kiln-muted'
            : 'text-kiln-dim';

/// One diff, rendered as files with colored lines — used by the branch page
/// and the commit page.
export function DiffView({ diff }: { diff: DiffFile[] }) {
    if (diff.length === 0) {
        return null;
    }

    return (
        <div className="space-y-4">
            {diff.map((file) => (
                <section key={file.path} className="min-w-0 overflow-hidden rounded-lg border border-kiln-border">
                    <h4 className="break-all border-b border-kiln-border bg-kiln-surface px-4 py-2 font-mono text-xs text-ember-bright">
                        {file.path}
                    </h4>
                    <ScrollX>
                        <pre className="bg-kiln-bg p-0 font-mono text-xs leading-5">
                            {file.lines.map((line, index) => (
                                <div key={index} className={`flex whitespace-pre px-4 ${diffLineClass(line.kind)}`}>
                                    <span className="w-12 shrink-0 select-none pr-3 text-right text-kiln-muted">
                                        {line.number ?? ''}
                                    </span>
                                    <span>{line.text}</span>
                                </div>
                            ))}
                        </pre>
                    </ScrollX>
                </section>
            ))}
        </div>
    );
}
