import { Link, router } from '@inertiajs/react';

import { EmptyState } from '../../components/empty_state';

type Commit = {
    sha: string;
    subject: string;
    author: string;
    email: string;
    date: string;
    change_request: { id: number; number: number; url: string } | null;
};
type BranchOption = { name: string; is_default: boolean };

type Props = {
    repository: { id: number; name: string };
    branch: string;
    default_branch: string;
    commits: Commit[];
    branches: BranchOption[];
};

const relative = (iso: string) => {
    const then = new Date(iso).getTime();
    const seconds = Math.max(0, Math.floor((Date.now() - then) / 1000));

    if (seconds < 60) return 'just now';
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return `${minutes} min ago`;
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return `${hours} h ago`;
    const days = Math.floor(hours / 24);
    if (days < 30) return `${days} d ago`;
    return new Date(iso).toLocaleDateString();
};

export default function Index({ repository, branch, default_branch, commits, branches }: Props) {
    return (
        <div className="mx-auto max-w-3xl">
            <Link
                href={`/repositories/${repository.id}?tab=code`}
                className="font-mono text-xs text-kiln-muted hover:text-kiln-text"
            >
                ← {repository.name}
            </Link>

            <div className="mt-2 flex flex-wrap items-center gap-2">
                <h1 className="font-mono text-2xl text-ember-bright">commits</h1>
                <select
                    aria-label="branch"
                    className="rounded border border-kiln-border bg-kiln-surface2 px-2 py-1 font-mono text-xs text-kiln-text"
                    value={branch}
                    onChange={(event) => {
                        router.visit(
                            `/repositories/${repository.id}/commits/${encodeURIComponent(event.target.value)}`,
                        );
                    }}
                >
                    {branches.map((option) => (
                        <option key={option.name} value={option.name}>
                            {option.name}
                            {option.is_default ? ' (default)' : ''}
                        </option>
                    ))}
                </select>
                {branch === default_branch && (
                    <span className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-ember-bright">
                        default
                    </span>
                )}
            </div>

            <section className="mt-6">
                {commits.length === 0 ? (
                    <EmptyState hint={`No commits on ${branch} yet.`} />
                ) : (
                    <ul className="space-y-1">
                        {commits.map((commit) => (
                            <li key={commit.sha} className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
                                <Link
                                    href={`/repositories/${repository.id}/commit/${commit.sha}`}
                                    className="font-mono text-xs text-ember-bright hover:underline"
                                >
                                    {commit.sha.slice(0, 7)}
                                </Link>
                                <span className="text-kiln-text">{commit.subject}</span>
                                {commit.change_request && (
                                    <Link
                                        href={commit.change_request.url}
                                        className="rounded bg-kiln-surface2 px-1.5 py-0.5 font-mono text-xs text-ember-bright hover:underline focus-visible:outline-2 focus-visible:outline-ember"
                                        title={`landed by change request #${commit.change_request.number}`}
                                    >
                                        CR #{commit.change_request.number}
                                    </Link>
                                )}
                                <span className="font-mono text-xs text-kiln-muted">{commit.author}</span>
                                <span className="font-mono text-xs text-kiln-muted">{commit.email}</span>
                                <span
                                    className="font-mono text-xs text-kiln-muted"
                                    title={new Date(commit.date).toLocaleString()}
                                >
                                    {relative(commit.date)}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </div>
    );
}
