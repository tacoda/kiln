/// Every event kind shown in the UI reads through one shared map, so a raw
/// `snake.case.kind` string never reaches the user. "Firing" is kiln flavour
/// in prose only; the familiar word here is "run".
export const KIND_LABELS: Record<string, string> = {
    'agent.dispatched': 'agent dispatched',
    'branch.created': 'branch created',
    'branch.deleted': 'branch deleted',
    'change_request.agent_filed': 'agent filed findings',
    'change_request.approved': 'approved',
    'change_request.closed': 'closed',
    'change_request.committed': 'committed',
    'change_request.landed': 'landed',
    'change_request.opened': 'opened',
    'change_request.rebase_aborted': 'rebase aborted',
    'change_request.rebase_conflict': 'rebase conflict',
    'change_request.rebased': 'rebased',
    'change_request.worktree_recreated': 'worktree recreated',
    'deploy.approved': 'deploy approved',
    'deploy.rejected': 'deploy rejected',
    'discussion.comment': 'commented',
    'firing.cancelled': 'run cancelled',
    'firing.failed': 'run failed',
    'firing.passed': 'run passed',
    'firing.started': 'run started',
    'repository.imported': 'repository imported',
    'workflow.created': 'workflow created',
    'workflow.updated': 'workflow updated',
};

/// The human label for one event kind. Unknown kinds are humanized
/// (dots and underscores become spaces) instead of rendered raw.
export function kindLabel(kind: string): string {
    return KIND_LABELS[kind] ?? kind.split(/[._]/).filter(Boolean).join(' ');
}
