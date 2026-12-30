import { WorkflowBuilder } from '../../components/workflow_builder';

/// The new-workflow page: the shared builder in create mode. The
/// deploy-gate environment input is admin-only, so the page forwards
/// the server-computed `can_admin` flag (issue #16).
export default function New({
    repository,
    can_admin,
}: {
    repository: { id: number; name: string };
    can_admin: boolean;
}) {
    return <WorkflowBuilder repository={repository} can_admin={can_admin} mode="new" />;
}
