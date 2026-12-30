/// Every event kind shown in the UI reads through one shared map, so a raw
/// `snake.case.kind` string never reaches the user. "Firing" is kiln flavour
/// in prose only; the familiar word here is "run".
export const KIND_LABELS: Record<string, string> = {
    'agent.dispatched': 'agent dispatched',
    'branch.created': 'branch created',
    'branch.deleted': 'branch deleted',
    'change_request.agent_filed': 'agent filed findings',
    'change_request.approved': 'approved',
    'change_request.changes_requested': 'changes requested',
    'change_request.closed': 'closed',
    'change_request.committed': 'committed',
    'change_request.landed': 'landed',
    'change_request.opened': 'opened',
    'change_request.rebase_aborted': 'rebase aborted',
    'change_request.rebase_conflict': 'rebase conflict',
    'change_request.rebased': 'rebased',
    'change_request.review_requested': 'review requested',
    'change_request.review_withdrawn': 'review withdrawn',
    'change_request.worktree_recreated': 'worktree recreated',
    'deploy.approved': 'deploy approved',
    'deploy.rejected': 'deploy rejected',
    'deployment.created': 'deployed',
    'discussion.comment': 'commented',
    'environment.added': 'environment added',
    'environment.key.added': 'key added',
    'environment.key.deleted': 'key deleted',
    'environment.key.rotated': 'key rotated',
    'environment.retired': 'environment retired',
    'firing.cancelled': 'run cancelled',
    'firing.failed': 'run failed',
    'firing.passed': 'run passed',
    'firing.started': 'run started',
    'issue.closed': 'issue closed',
    'issue.commented': 'issue commented',
    'issue.opened': 'issue opened',
    'issue.reopened': 'issue reopened',
    'member.added': 'member added',
    'member.removed': 'member removed',
    'member.role_changed': 'member role changed',
    'mirror.added': 'mirror added',
    'mirror.disabled': 'mirror disabled',
    'mirror.sync_failed': 'mirror sync failed',
    'mirror.sync_requested': 'mirror sync requested',
    'mirror.synced': 'mirror synced',
    'mirror.updated': 'mirror updated',
    'repository.created': 'repository created',
    'repository.imported': 'repository imported',
    'workflow.created': 'workflow created',
    'workflow.updated': 'workflow updated',
};

/// The human label for one event kind. Unknown kinds are humanized
/// (dots and underscores become spaces) instead of rendered raw.
export function kindLabel(kind: string): string {
    return KIND_LABELS[kind] ?? kind.split(/[._]/).filter(Boolean).join(' ');
}
