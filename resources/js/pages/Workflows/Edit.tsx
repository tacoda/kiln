import { WorkflowBuilder } from '../../components/workflow_builder';

type Props = {
    repository: { id: number; name: string };
    path: string;
    name: string;
    raw: string;
    workflow: unknown;
    unrepresentable: string | null;
    parse_error: string | null;
};

/// The edit-workflow page: the shared builder prefilled from the parsed file
/// on the default branch, in form mode when the form can represent it and in
/// raw mode otherwise.
export default function Edit({ repository, path, raw, workflow, unrepresentable, parse_error }: Props) {
    return (
        <WorkflowBuilder
            repository={repository}
            mode="edit"
            path={path}
            initialRaw={raw}
            initialModel={workflow}
            unrepresentable={unrepresentable}
            parseError={parse_error}
        />
    );
}
