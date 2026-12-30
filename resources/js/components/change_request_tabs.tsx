import { Tabs } from './tabs';

export type ChangeRequestTab = 'overview' | 'files' | 'diff' | 'impact' | 'runs';

/// The change request's primary navigation: five real links, so every view
/// has a shareable URL and the active tab is visible on each page.
export function ChangeRequestTabs({ changeRequestId, active }: { changeRequestId: number; active: ChangeRequestTab }) {
    const base = `/change-requests/${changeRequestId}`;

    return (
        <Tabs
            className="mt-6"
            tabs={[
                { label: 'Overview', href: base, active: active === 'overview' },
                { label: 'Files', href: `${base}/files`, active: active === 'files' },
                { label: 'Diff', href: `${base}/diff`, active: active === 'diff' },
                { label: 'Impact', href: `${base}/plan`, active: active === 'impact' },
                { label: 'Runs', href: `${base}?tab=runs`, active: active === 'runs' },
            ]}
        />
    );
}
