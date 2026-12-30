import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Button } from '../../components/button';
import { FormField } from '../../components/form_field';

/// The normalized host of a typed URL — lowercased, one trailing dot
/// stripped, userinfo ignored — matching how hosts are stored server-side,
/// so the hint compares like with like. Null until the URL has a scheme.
function urlHost(url: string): string | null {
    const match = /^[a-z][a-z0-9+.-]*:\/\/([^/?#]*)/i.exec(url.trim());
    if (!match) return null;

    let authority = match[1];
    const at = authority.lastIndexOf('@');
    if (at >= 0) authority = authority.slice(at + 1);

    authority = authority.toLowerCase();
    if (authority.endsWith('.')) authority = authority.slice(0, -1);

    return authority === '' ? null : authority;
}

/// The focused create/import page for a new repository. The create form
/// offers a name, an optional description and the starter-CI checkbox — no
/// legacy per-line commands field, no inline mirror fields. The import
/// section brings in an existing URL, public or private: when the typed
/// URL's host has a stored credential, the field hints at it inline. Both
/// sections post to POST /repositories; the server branches on import_url.
export default function New() {
    const [starterCi, setStarterCi] = useState(true);
    const [importUrl, setImportUrl] = useState('');
    // Validation errors arrive in the shared page props; reading them from the
    // page (not the form state) keeps them visible after the response swaps the
    // page in, because this shell re-resolves the page component on every visit.
    // git_source_hosts carries host strings only, never a token.
    const { errors, git_source_hosts } = usePage<{ errors: Record<string, string>; git_source_hosts: string[] }>()
        .props;

    const importHost = urlHost(importUrl);
    const importHint =
        importHost !== null && git_source_hosts.includes(importHost)
            ? `A stored credential for ${importHost} will authenticate this import — the token never leaves the server.`
            : "The remote's history is cloned into kiln. For a private HTTPS URL, store a host credential in Settings first.";

    return (
        <div className="mx-auto max-w-3xl">
            <h1 className="font-mono text-2xl text-ember-bright">new repository</h1>
            <p className="mt-1 text-sm text-kiln-muted">
                Create a fresh repository with a first commit, or import an existing public one.
            </p>

            <Form
                action="/repositories"
                method="post"
                className="mt-8 space-y-8"
                transform={(data) => ({ ...data, starter_ci: starterCi })}
            >
                {({ processing }) => (
                    <>
                        <section
                            aria-labelledby="new-repository-create"
                            className="rounded-lg border border-kiln-border p-5"
                        >
                            <h2
                                id="new-repository-create"
                                className="mb-4 font-mono text-xs uppercase tracking-wider text-kiln-muted"
                            >
                                Create
                            </h2>
                            <div className="space-y-3">
                                <FormField name="name" label="Name" placeholder="repository-name" error={errors.name} />
                                <FormField
                                    name="description"
                                    label="Description (optional)"
                                    placeholder="what this repository is for"
                                    error={errors.description}
                                />
                                <div>
                                    <label className="flex items-center gap-2 font-mono text-sm text-kiln-dim">
                                        <input
                                            type="checkbox"
                                            name="starter_ci"
                                            checked={starterCi}
                                            onChange={(event) => setStarterCi(event.target.checked)}
                                            className="accent-ember"
                                        />
                                        Add a starter CI workflow
                                    </label>
                                    <p className="mt-1 text-xs text-kiln-muted">
                                        Seeds <code className="font-mono">.kiln/workflows/ci.toml</code> with one
                                        editable job that fires on every push and change request. Uncheck to start with
                                        just the README.
                                    </p>
                                    {errors.starter_ci && (
                                        <p role="alert" className="mt-1 text-xs text-kiln-danger">
                                            {errors.starter_ci}
                                        </p>
                                    )}
                                </div>
                            </div>
                            <div className="mt-5">
                                <Button type="submit" processing={processing}>
                                    Create repository
                                </Button>
                            </div>
                        </section>

                        <section
                            aria-labelledby="new-repository-import"
                            className="rounded-lg border border-kiln-border p-5"
                        >
                            <h2
                                id="new-repository-import"
                                className="mb-4 font-mono text-xs uppercase tracking-wider text-kiln-muted"
                            >
                                Import from an existing URL
                            </h2>
                            <FormField
                                name="import_url"
                                label="URL"
                                placeholder="https://github.com/owner/repo"
                                hint={importHint}
                                error={errors.import_url}
                                onChange={(event) => setImportUrl(event.currentTarget.value)}
                            />
                            <div className="mt-5">
                                <Button type="submit" variant="secondary" processing={processing}>
                                    Import repository
                                </Button>
                            </div>
                        </section>
                    </>
                )}
            </Form>
        </div>
    );
}
