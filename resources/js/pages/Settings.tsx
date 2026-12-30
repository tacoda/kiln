import { useState } from 'react';

import { Form, Link } from '@inertiajs/react';

import { Button } from '../components/button';
import { ConfirmForm } from '../components/confirm_form';
import { FormField } from '../components/form_field';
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
    llm_test_ok: boolean | null;
    llm_test_error: string | null;
    agent_tools: string[];
    available_tools: string[];
    mcp_servers_text: string;
    mcp_servers_with_auth: string[];
    agent_skills: { name: string; source: string; enabled: boolean }[];
    agent_plugins: { name: string; version: string; source: string; enabled: boolean }[];
    notification_preferences: Record<string, boolean>;
    git_source_hosts: string[];
};

/// The notification categories, in display order, with their JSON key and
/// label. Unchecked categories write no notification and send no mail.
const NOTIFICATION_CATEGORIES = [
    { key: 'comments_reviews', label: 'Comments & reviews' },
    { key: 'run_results', label: 'Run results' },
    { key: 'approvals_deploys', label: 'Waiting approvals & deploys' },
    { key: 'agent_sessions', label: 'Agent sessions' },
    { key: 'repository_admin', label: 'Repository & admin changes' },
] as const;

/// The anchored sections of the settings page; the nav links to each
/// section's anchor.
const SECTIONS = [
    { id: 'account-security', label: 'Account & security' },
    { id: 'notifications', label: 'Notifications' },
    { id: 'git-token', label: 'Git access tokens' },
    { id: 'agent-provider', label: 'Agent provider' },
    { id: 'agent-capabilities', label: 'Agent capabilities' },
    { id: 'skills-plugins', label: 'Skills & plugins' },
    { id: 'git-source-credentials', label: 'Git source credentials' },
] as const;

export default function Settings({
    name,
    email,
    has_git_token,
    git_token,
    llm_provider,
    llm_base_url,
    llm_model,
    llm_api_key_set,
    llm_test_ok,
    llm_test_error,
    agent_tools,
    available_tools,
    mcp_servers_text,
    mcp_servers_with_auth,
    agent_skills,
    agent_plugins,
    notification_preferences,
    git_source_hosts,
}: Props) {
    return (
        <div className="mx-auto max-w-2xl">
            <header className="mb-8 flex items-center gap-2">
                <KilnMark className="h-6 w-6 text-ember" />
                <h1 className="font-mono text-xl text-ember-bright">settings</h1>
            </header>

            <nav
                aria-label="Settings sections"
                className="mb-8 flex flex-wrap gap-x-4 gap-y-1 rounded-lg border border-kiln-border p-3 font-mono text-xs"
            >
                {SECTIONS.map((section) => (
                    <Link key={section.id} href={`#${section.id}`} className="text-kiln-dim hover:text-ember-bright">
                        {section.label}
                    </Link>
                ))}
            </nav>

            <section id="account-security" className="mb-8 rounded-lg border border-kiln-border p-5">
                <h2 className="mb-3 text-sm font-medium text-kiln-dim">Account &amp; security</h2>
                <p className="mb-4 break-all font-mono text-sm text-kiln-dim">
                    {name} · {email}
                </p>

                <Form action="/settings/password" method="post" className="space-y-3">
                    {({ errors, processing, recentlySuccessful }) => (
                        <>
                            <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                                Change password
                            </h3>
                            <FormField
                                name="current_password"
                                type="password"
                                label="Current password"
                                placeholder="Current password"
                                autoComplete="current-password"
                                error={errors.current_password}
                            />
                            <FormField
                                name="password"
                                type="password"
                                label="New password"
                                hint="8+ characters"
                                placeholder="New password (8+ characters)"
                                autoComplete="new-password"
                                error={errors.password}
                            />
                            <FormField
                                name="password_confirmation"
                                type="password"
                                label="Confirm new password"
                                placeholder="Confirm new password"
                                autoComplete="new-password"
                                error={errors.password_confirmation}
                            />
                            <Button type="submit" processing={processing}>
                                Change password
                            </Button>
                            {recentlySuccessful && <p className="text-xs text-kiln-success">Password updated.</p>}
                        </>
                    )}
                </Form>
            </section>

            <section id="notifications" className="mb-8 rounded-lg border border-kiln-border p-5">
                <h2 className="mb-3 text-sm font-medium text-kiln-dim">Notifications</h2>
                <p className="mb-4 text-sm text-kiln-dim">
                    What the kiln tells you about, in the app and by mail. Every category is on unless you turn it off
                    here.
                </p>
                <NotificationPreferencesForm initial={notification_preferences} />
            </section>

            <section id="git-token" className="mb-8 rounded-lg border border-kiln-border p-5">
                <h2 className="mb-3 text-sm font-medium text-kiln-dim">Git access token</h2>
                <p className="mb-4 text-sm text-kiln-dim">
                    Authenticates pushes over git's smart HTTP protocol. kiln stores only a SHA-256 of the token, so a
                    minted one is shown exactly once.
                </p>

                {git_token && (
                    <div className="mb-4 rounded-md border border-ember/50 bg-ember/10 p-3">
                        <p className="mb-1 font-mono text-xs text-ember-bright">
                            Copy it now; it won't be shown again.
                        </p>
                        <code className="break-all font-mono text-sm text-kiln-text">{git_token}</code>
                    </div>
                )}

                {has_git_token ? (
                    <ConfirmForm
                        action="/settings/tokens"
                        title="Replace the stored git token?"
                        body="The old token stops working immediately and the new one is shown exactly once. Anything using the old token must be updated. This cannot be undone."
                        confirmLabel="replace token"
                        label="Replace token"
                        variant="danger"
                    />
                ) : (
                    <Form action="/settings/tokens" method="post">
                        {({ processing }) => (
                            <Button type="submit" processing={processing}>
                                Create token
                            </Button>
                        )}
                    </Form>
                )}
            </section>

            <section id="agent-provider" className="mb-8 rounded-lg border border-kiln-border p-5">
                <h2 className="mb-3 text-sm font-medium text-kiln-dim">Agent provider</h2>
                <p className="mb-4 text-sm text-kiln-dim">
                    Agent dispatches talk to an Anthropic-compatible endpoint. The key is stored encrypted and is never
                    shown again. Set a base URL to use a self-hosted gateway or proxy.
                </p>

                <p className="mb-4 font-mono text-xs text-kiln-muted">
                    Stored: provider {llm_provider ?? 'none'} · base URL {llm_base_url ?? 'default'} · model{' '}
                    {llm_model ?? 'default'} · key {llm_api_key_set ? 'set' : 'not set'}
                </p>

                {llm_api_key_set && <p className="mb-3 font-mono text-xs text-kiln-success">A key is stored.</p>}

                {llm_test_ok !== null && (
                    <p className={`mb-3 font-mono text-xs ${llm_test_ok ? 'text-kiln-success' : 'text-kiln-danger'}`}>
                        {llm_test_ok
                            ? 'Connection OK — the base URL, key and model answered.'
                            : `Connection failed: ${llm_test_error ?? 'unknown error'}`}
                    </p>
                )}

                <Form action="/settings/llm/test" method="post" className="mb-4">
                    {({ processing }) => (
                        <Button type="submit" processing={processing} variant="ghost" className="px-3 py-1.5 text-xs">
                            Test connection
                        </Button>
                    )}
                </Form>

                <Form action="/settings/llm" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <FormField
                                as="select"
                                name="provider"
                                label="Provider"
                                defaultValue="anthropic"
                                error={errors.provider}
                            >
                                <option value="anthropic">Anthropic-compatible</option>
                            </FormField>
                            <FormField
                                name="base_url"
                                label="Base URL (optional)"
                                defaultValue={llm_base_url ?? ''}
                                placeholder="https://gateway.example"
                                error={errors.base_url}
                            />
                            <FormField
                                name="api_key"
                                type="password"
                                label="API key"
                                hint={llm_api_key_set ? 'Leave empty to keep the stored key' : undefined}
                                placeholder={llm_api_key_set ? 'API key (leave empty to keep)' : 'API key'}
                                error={errors.api_key}
                            />
                            <FormField
                                name="model"
                                label="Model (optional)"
                                defaultValue={llm_model ?? ''}
                                placeholder="claude-sonnet-4-5"
                                error={errors.model}
                            />
                            <Button type="submit" processing={processing}>
                                Connect provider
                            </Button>
                        </>
                    )}
                </Form>
            </section>

            <section id="agent-capabilities" className="mb-8 rounded-lg border border-kiln-border p-5">
                <h2 className="mb-3 text-sm font-medium text-kiln-dim">Agent capabilities</h2>
                <p className="mb-4 text-sm text-kiln-dim">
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
                                        className="flex flex-wrap items-center gap-2 break-all font-mono text-sm text-kiln-dim"
                                    >
                                        <input
                                            type="checkbox"
                                            name="tools[]"
                                            value={tool}
                                            defaultChecked={agent_tools.includes(tool)}
                                            className="accent-ember"
                                        />
                                        {tool}
                                    </label>
                                ))}
                            </fieldset>
                            {errors.tools && <p className="text-xs text-kiln-danger">{errors.tools}</p>}
                            <FormField
                                as="textarea"
                                name="mcp_servers"
                                label="MCP servers, one per line"
                                rows={3}
                                defaultValue={mcp_servers_text}
                                placeholder={'# name url\nfilesystem https://mcp.example.com/mcp'}
                                error={errors.mcp_servers}
                            />
                            <FormField
                                as="textarea"
                                name="mcp_auth"
                                label="MCP server auth (optional)"
                                rows={3}
                                placeholder={'# name bearer TOKEN\n# name header X-Api-Key VALUE\n# name clear'}
                                hint={
                                    mcp_servers_with_auth.length > 0
                                        ? `auth stored for: ${mcp_servers_with_auth.join(', ')} — values are never shown again`
                                        : 'bearer token or custom headers per server; stored encrypted, never shown'
                                }
                                error={errors.mcp_auth}
                            />
                            <Button type="submit" processing={processing}>
                                Save agent capabilities
                            </Button>
                        </>
                    )}
                </Form>
            </section>

            <section id="skills-plugins" className="mb-8 rounded-lg border border-kiln-border p-5">
                <h2 className="mb-3 text-sm font-medium text-kiln-dim">Skills &amp; plugins</h2>

                <h3 className="mb-2 font-mono text-xs uppercase tracking-wider text-kiln-muted">Skills</h3>
                <p className="mb-4 text-sm text-kiln-dim">
                    Installed skills are injected into every agent you dispatch. Install from a git URL or a local
                    directory containing a <code className="font-mono">SKILL.md</code>.
                </p>

                <ul className="mb-4 space-y-2">
                    {agent_skills.map((skill) => (
                        <li
                            key={skill.name}
                            className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-kiln-border px-3 py-2"
                        >
                            <div className="min-w-0">
                                <p className="break-words font-mono text-sm text-kiln-text">{skill.name}</p>
                                <p className="break-all font-mono text-xs text-kiln-muted">{skill.source}</p>
                            </div>
                            <ConfirmForm
                                action="/settings/agent-skills/delete"
                                title={`Delete the skill “${skill.name}”?`}
                                body="The skill is removed from every agent you dispatch from now on. This cannot be undone."
                                confirmLabel="delete skill"
                                label="remove"
                                variant="ghost"
                                buttonClassName="font-mono text-xs text-kiln-muted hover:text-kiln-danger"
                                className="shrink-0"
                            >
                                <input type="hidden" name="name" value={skill.name} />
                            </ConfirmForm>
                        </li>
                    ))}
                    {agent_skills.length === 0 && <li className="text-sm text-kiln-muted">No skills installed.</li>}
                </ul>

                <Form action="/settings/agent-skills" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <FormField name="name" label="Skill name" placeholder="skill name" error={errors.name} />
                            <FormField
                                name="source"
                                label="Source"
                                placeholder="git URL or local directory"
                                error={errors.source}
                            />
                            <Button type="submit" processing={processing}>
                                Install skill
                            </Button>
                        </>
                    )}
                </Form>

                <h3 className="mb-2 mt-8 font-mono text-xs uppercase tracking-wider text-kiln-muted">Plugins</h3>
                <p className="mb-4 text-sm text-kiln-dim">
                    Agent plugins are packages that shape what your agents can do — instructions they follow and MCP
                    servers whose tools they gain. Install from a git URL or a local directory containing a{' '}
                    <code className="font-mono">kiln.agent-plugin.json</code>.
                </p>

                <ul className="mb-4 space-y-2">
                    {agent_plugins.map((plugin) => (
                        <li
                            key={plugin.name}
                            className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-kiln-border px-3 py-2"
                        >
                            <div className="min-w-0">
                                <p className="break-words font-mono text-sm text-kiln-text">
                                    {plugin.name} <span className="text-kiln-muted">v{plugin.version}</span>
                                </p>
                                <p className="break-all font-mono text-xs text-kiln-muted">{plugin.source}</p>
                            </div>
                            <ConfirmForm
                                action="/settings/agent-plugins/delete"
                                title={`Delete the plugin “${plugin.name}”?`}
                                body="The plugin's instructions and tools are removed from every agent you dispatch from now on. This cannot be undone."
                                confirmLabel="delete plugin"
                                label="remove"
                                variant="ghost"
                                buttonClassName="font-mono text-xs text-kiln-muted hover:text-kiln-danger"
                                className="shrink-0"
                            >
                                <input type="hidden" name="name" value={plugin.name} />
                            </ConfirmForm>
                        </li>
                    ))}
                    {agent_plugins.length === 0 && (
                        <li className="text-sm text-kiln-muted">No agent plugins installed.</li>
                    )}
                </ul>

                <Form action="/settings/agent-plugins" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <FormField
                                name="source"
                                label="Plugin package source"
                                placeholder="git URL or local directory of the plugin package"
                                error={errors.source}
                            />
                            <Button type="submit" processing={processing}>
                                Install agent plugin
                            </Button>
                        </>
                    )}
                </Form>
            </section>

            <section id="git-source-credentials" className="mb-8 rounded-lg border border-kiln-border p-5">
                <h2 className="mb-3 text-sm font-medium text-kiln-dim">Git source credentials</h2>
                <p className="mb-4 text-sm text-kiln-dim">
                    Credentials for private git hosts, used when importing a repository or installing a skill or plugin
                    from one. Tokens are stored encrypted and never shown again — only the hosts are listed.
                </p>

                <ul className="mb-4 space-y-2">
                    {git_source_hosts.map((host) => (
                        <li
                            key={host}
                            className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-kiln-border px-3 py-2"
                        >
                            <p className="break-all font-mono text-sm text-kiln-text">{host}</p>
                            <ConfirmForm
                                action="/settings/git-source-credentials/delete"
                                title={`Delete the credential for “${host}”?`}
                                body="Imports and installs for this host will need authentication again. This cannot be undone."
                                confirmLabel="delete credential"
                                label="remove"
                                variant="ghost"
                                buttonClassName="font-mono text-xs text-kiln-muted hover:text-kiln-danger"
                                className="shrink-0"
                            >
                                <input type="hidden" name="host" value={host} />
                            </ConfirmForm>
                        </li>
                    ))}
                    {git_source_hosts.length === 0 && (
                        <li className="text-sm text-kiln-muted">No git source credentials stored.</li>
                    )}
                </ul>

                <Form action="/settings/git-source-credentials" method="post" className="space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <h3 className="font-mono text-xs uppercase tracking-wider text-kiln-muted">
                                Add or replace a host credential
                            </h3>
                            <FormField
                                name="host"
                                label="Host"
                                placeholder="github.com"
                                hint="Bare host only — no scheme, user:pass@, or path; a port is allowed"
                                error={errors.host}
                            />
                            <FormField
                                name="token"
                                type="password"
                                label="Token"
                                placeholder="Access token for the host"
                                autoComplete="off"
                                error={errors.token}
                            />
                            <Button type="submit" processing={processing}>
                                Save credential
                            </Button>
                        </>
                    )}
                </Form>
            </section>
        </div>
    );
}

/// The notification category checkboxes. State is local until saved, and the
/// submitted payload carries real booleans for every category, so an
/// unchecked box lands as `false`, not as a missing key.
function NotificationPreferencesForm({ initial }: { initial: Record<string, boolean> }) {
    const [categories, setCategories] = useState<Record<string, boolean>>(() => {
        const state: Record<string, boolean> = {};
        for (const { key } of NOTIFICATION_CATEGORIES) {
            state[key] = initial[key] ?? true;
        }
        return state;
    });

    return (
        <Form
            action="/settings/notifications"
            method="post"
            transform={() => ({ ...categories })}
            className="space-y-3"
        >
            {({ errors, processing, recentlySuccessful }) => (
                <>
                    <fieldset className="space-y-2">
                        {NOTIFICATION_CATEGORIES.map(({ key, label }) => (
                            <label key={key} className="flex flex-wrap items-center gap-2 text-sm text-kiln-dim">
                                <input
                                    type="checkbox"
                                    checked={categories[key]}
                                    onChange={(event) => setCategories({ ...categories, [key]: event.target.checked })}
                                    className="accent-ember"
                                />
                                {label}
                            </label>
                        ))}
                    </fieldset>
                    {Object.entries(errors).map(([field, message]) => (
                        <p key={field} className="text-xs text-kiln-danger">
                            {message}
                        </p>
                    ))}
                    <Button type="submit" processing={processing}>
                        Save notification preferences
                    </Button>
                    {recentlySuccessful && <p className="text-xs text-kiln-success">Preferences saved.</p>}
                </>
            )}
        </Form>
    );
}
