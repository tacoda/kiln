import { Tabs } from './tabs';

/// The repository's sections. Every entry is a real link, so each one is
/// deep-linkable; `history` is its own page, the rest live in the
/// repository page's ?tab= state.
export const REPOSITORY_TABS: { key: string; label: string }[] = [
    { key: 'code', label: 'Code' },
    { key: 'changes', label: 'Changes' },
    { key: 'issues', label: 'Issues' },
    { key: 'runs', label: 'Runs' },
    { key: 'workflows', label: 'Workflows' },
    { key: 'deploys', label: 'Deploys' },
    { key: 'members', label: 'Members' },
    { key: 'branches', label: 'Branches' },
    { key: 'mirror', label: 'Mirror' },
    { key: 'history', label: 'History' },
];

export function RepositoryTabs({
    repositoryId,
    active,
    className = '',
    tabs = REPOSITORY_TABS,
}: {
    repositoryId: number;
    active: string;
    className?: string;
    tabs?: { key: string; label: string }[];
}) {
    return (
        <Tabs
            className={className}
            tabs={tabs.map((tab) => ({
                label: tab.label,
                href:
                    tab.key === 'history'
                        ? `/repositories/${repositoryId}/history`
                        : `/repositories/${repositoryId}?tab=${encodeURIComponent(tab.key)}`,
                active: tab.key === active,
            }))}
        />
    );
}
