/// Journey event kinds as the interface reads them.
export const KIND_LABELS: Record<string, string> = {
    'firing.started': 'firing started',
    'firing.passed': 'firing passed',
    'firing.failed': 'firing failed',
    'agent.dispatched': 'agent dispatched',
    'discussion.comment': 'commented',
    'change_request.opened': 'opened',
    'change_request.committed': 'committed',
    'change_request.landed': 'landed',
    'deploy.approved': 'deploy gate approved',
    'deploy.rejected': 'deploy gate rejected',
    'firing.cancelled': 'firing cancelled',
};
