import { KilnMark } from '../../components/kiln_mark';

export default function Login() {
    return (
        <main className="flex min-h-screen items-center justify-center bg-zinc-950 text-zinc-200">
            <div className="w-80 space-y-6 text-center">
                <div className="flex items-center justify-center gap-2">
                    <KilnMark className="h-9 w-9 text-amber-500" />
                    <h1 className="font-mono text-2xl tracking-tight text-amber-400">kiln</h1>
                </div>
                <p className="text-sm text-zinc-400">A free, self-hosted git forge with builds.</p>
                <a
                    href="/auth/github/redirect"
                    className="block rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400"
                >
                    Continue with GitHub
                </a>
                <p className="font-mono text-xs text-zinc-500">Password logins are not offered; GitHub signs you in.</p>
            </div>
        </main>
    );
}
