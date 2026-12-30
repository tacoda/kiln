// The Inertia props every page shares, produced once in
// HandleInertiaRequests::share. The layout, palette and pages read these
// through usePage<SharedProps>() instead of re-declaring local prop types.

export type AuthUser = { id: number; name: string; email: string; is_admin: boolean } | null;

export type PaletteRepository = { id: number; name: string };

export type PaletteChangeRequest = {
    id: number;
    number: number;
    title: string;
    repository: { name: string };
};

export type PaletteRun = {
    id: number;
    branch: string;
    status: string;
    trigger: string;
    repository: { id: number; name: string };
};

export type SharedProps = {
    name: string;
    auth: { user: AuthUser };
    features: Record<string, unknown>;
    palette: {
        repositories: PaletteRepository[];
        change_requests: PaletteChangeRequest[];
        runs: PaletteRun[];
    };
    notifications: { unread_count: number };
    admin_link: string | null;
    old: unknown;
    errors: Record<string, string>;
    flash: { error?: string; success?: string };
};
