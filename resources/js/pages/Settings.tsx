import { Form } from '@inertiajs/react';

import { KilnMark } from '../components/kiln_mark';

type Props = {
    name: string;
    email: string;
    has_git_token: boolean;
    git_token: string | null;
    llm_provider: string | null;
    llm_base_url: string | null;
    llm_model: string | null;
    llm_api_key_set: boolean;
    agent_tools: string[];
    available_tools: string[];
    mcp_servers_text: string;
    agent_skills: { name: string; source: string; enabled: boolean }[];
    agent_plugins: { name: string; version: string; source: string; enabled: boolean }[];
};

export default function Settings({
    name,
    email,
    has_git_token,
    git_token,
    llm_base_url,
    llm_model,
    llm_api_key_set,
    agent_tools,
    available_tools,
    mcp_servers_text,
    agent_skills,
    agent_plugins,
}: Props) {
    return (
        <div className="mx-auto max-w-2xl">
            <header className="mb-8 flex items-center gap-2">
                <KilnMark className="h-6 w-6 text-amber-500" />
                <h1 className="font-mono text-xl text-amber-400">settings</h1>
            </header>

            <section className="mb-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Account</h2>
                <p className="font-mono text-sm text-zinc-400">
                    {name} · {email}
                </p>
            </section>

            <section className="rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Git access token</h2>
                <p className="mb-4 text-sm text-zinc-400">
                    Authenticates pushes over git's smart HTTP protocol. kiln stores only a SHA-256 of the token, so a
                    minted one is shown exactly once.
                </p>

                {git_token && (
                    <div className="mb-4 rounded-md border border-amber-800 bg-amber-950/40 p-3">
                        <p className="mb-1 font-mono text-xs text-amber-300">Copy it now; it won't be shown again.</p>
                        <code className="font-mono text-sm text-zinc-100">{git_token}</code>
                    </div>
                )}

                <Form action="/settings/tokens" method="post">
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                        >
                            {has_git_token ? 'Replace token' : 'Create token'}
                        </button>
                    )}
                </Form>
            </section>
            <section className="rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">LLM provider</h2>
                <p className="mb-4 text-sm text-zinc-400">
                    Agent dispatches talk to an Anthropic-compatible endpoint. The key is stored encrypted and is never
                    shown again. Set a base URL to use a self-hosted gateway or proxy.
                </p>

                {llm_api_key_set && <p className="mb-3 font-mono text-xs text-emerald-400">A key is stored.</p>}

                <Form action="/settings/llm" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <select
                                name="provider"
                                defaultValue="anthropic"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            >
                                <option value="anthropic">Anthropic-compatible</option>
                            </select>
                            {errors.provider && <p className="text-xs text-red-400">{errors.provider}</p>}
                            <input
                                name="base_url"
                                defaultValue={llm_base_url ?? ''}
                                placeholder="Base URL (optional, e.g. https://gateway.example)"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            <input
                                name="api_key"
                                type="password"
                                placeholder={llm_api_key_set ? 'API key (leave empty to keep)' : 'API key'}
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            {errors.api_key && <p className="text-xs text-red-400">{errors.api_key}</p>}
                            <input
                                name="model"
                                defaultValue={llm_model ?? ''}
                                placeholder="Model (optional, e.g. claude-sonnet-4-5)"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                            >
                                Connect provider
                            </button>
                        </>
                    )}
                </Form>
            </section>
            <section className="mt-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">What agents can do</h2>
                <p className="mb-4 text-sm text-zinc-400">
                    Agents dispatched on your change requests get exactly these tools. External MCP servers add their
                    tools on top — one per line as <code className="font-mono">name url</code>.
                </p>

                <Form action="/settings/agents" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <fieldset className="space-y-2">
                                {available_tools.map((tool) => (
                                    <label
                                        key={tool}
                                        className="flex items-center gap-2 font-mono text-sm text-zinc-300"
                                    >
                                        <input
                                            type="checkbox"
                                            name="tools[]"
                                            value={tool}
                                            defaultChecked={agent_tools.includes(tool)}
                                            className="accent-amber-500"
                                        />
                                        {tool}
                                    </label>
                                ))}
                            </fieldset>
                            {errors.tools && <p className="text-xs text-red-400">{errors.tools}</p>}
                            <textarea
                                name="mcp_servers"
                                rows={3}
                                defaultValue={mcp_servers_text}
                                placeholder={'# name url\nfilesystem https://mcp.example.com/mcp'}
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            {errors.mcp_servers && <p className="text-xs text-red-400">{errors.mcp_servers}</p>}
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                            >
                                Save agent capabilities
                            </button>
                        </>
                    )}
                </Form>
            </section>
            <section className="mt-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Agent skills</h2>
                <p className="mb-4 text-sm text-zinc-400">
                    Installed skills are injected into every agent you dispatch. Install from a git URL or a local
                    directory containing a <code className="font-mono">SKILL.md</code>.
                </p>

                <ul className="mb-4 space-y-2">
                    {agent_skills.map((skill) => (
                        <li
                            key={skill.name}
                            className="flex items-center justify-between rounded-md border border-zinc-800 px-3 py-2"
                        >
                            <div>
                                <p className="font-mono text-sm text-zinc-200">{skill.name}</p>
                                <p className="font-mono text-xs text-zinc-500">{skill.source}</p>
                            </div>
                            <Form action="/settings/agent-skills/delete" method="post">
                                <input type="hidden" name="name" value={skill.name} />
                                <button type="submit" className="font-mono text-xs text-zinc-500 hover:text-red-400">
                                    remove
                                </button>
                            </Form>
                        </li>
                    ))}
                    {agent_skills.length === 0 && <li className="text-sm text-zinc-500">No skills installed.</li>}
                </ul>

                <Form action="/settings/agent-skills" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <input
                                name="name"
                                placeholder="skill name"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            {errors.name && <p className="text-xs text-red-400">{errors.name}</p>}
                            <input
                                name="source"
                                placeholder="git URL or local directory"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            {errors.source && <p className="text-xs text-red-400">{errors.source}</p>}
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                            >
                                Install skill
                            </button>
                        </>
                    )}
                </Form>
            </section>
            <section className="mt-8 rounded-lg border border-zinc-800 p-5">
                <h2 className="mb-3 text-sm font-medium text-zinc-300">Agent plugins</h2>
                <p className="mb-4 text-sm text-zinc-400">
                    Agent plugins are packages that shape what your agents can do — instructions they follow and MCP
                    servers whose tools they gain. Install from a git URL or a local directory containing a{' '}
                    <code className="font-mono">kiln.agent-plugin.json</code>.
                </p>

                <ul className="mb-4 space-y-2">
                    {agent_plugins.map((plugin) => (
                        <li
                            key={plugin.name}
                            className="flex items-center justify-between rounded-md border border-zinc-800 px-3 py-2"
                        >
                            <div>
                                <p className="font-mono text-sm text-zinc-200">
                                    {plugin.name} <span className="text-zinc-500">v{plugin.version}</span>
                                </p>
                                <p className="font-mono text-xs text-zinc-500">{plugin.source}</p>
                            </div>
                            <Form action="/settings/agent-plugins/delete" method="post">
                                <input type="hidden" name="name" value={plugin.name} />
                                <button type="submit" className="font-mono text-xs text-zinc-500 hover:text-red-400">
                                    remove
                                </button>
                            </Form>
                        </li>
                    ))}
                    {agent_plugins.length === 0 && (
                        <li className="text-sm text-zinc-500">No agent plugins installed.</li>
                    )}
                </ul>

                <Form action="/settings/agent-plugins" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <input
                                name="source"
                                placeholder="git URL or local directory of the plugin package"
                                className="w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                            />
                            {errors.source && <p className="text-xs text-red-400">{errors.source}</p>}
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-amber-500 px-4 py-2 text-sm font-medium text-zinc-950 hover:bg-amber-400 disabled:opacity-50"
                            >
                                Install agent plugin
                            </button>
                        </>
                    )}
                </Form>
            </section>
        </div>
    );
}
