import { WorkflowBuilder } from '../../components/workflow_builder';

/// The new-workflow page: the shared builder in create mode.
export default function New({ repository }: { repository: { id: number; name: string } }) {
    return <WorkflowBuilder repository={repository} mode="new" />;
}
