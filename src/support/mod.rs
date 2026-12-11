mod agent_config;
pub mod artifacts;
mod code_plan;
mod git;
mod git_token;
mod refusal;
mod shell;
mod worktree;

pub use agent_config::{AgentConfig, AgentPlugin, AgentSkill, INTERNAL_TOOLS, McpServer, PluginManifest};
pub use artifacts as artifact_store;
pub use refusal::{Refusal, refused};
pub use shell::shell;

pub use code_plan::{CodePlan, code_plan};
pub use git::{
    attach_worktree, build_dir, configure_repository, create_change_branch, create_repository, default_branch,
    delete_branch, ensure_repository_dir, head_sha, install_trunk_hook, is_ancestor, merge_dir, remove_worktree,
    repository_dir, seed_repository, update_branch_ref, workflow_files, worktree_dir,
};
pub use git_token::{
    authenticate as authenticate_git_token, authenticate_bearer as authenticate_api_token, hash as git_token_hash,
    issue as issue_git_token,
};
pub use worktree::{
    DiffFile, DiffLine, abort_rebase as abort_rebase_worktree, commit as commit_worktree,
    conflicts as worktree_conflicts, continue_rebase as continue_rebase_worktree, delete as delete_worktree_file,
    diff as worktree_diff, dir as worktree_dir_of, exists as worktree_exists, files as worktree_files,
    fire_checks as fire_change_checks, fire_config_check, jail as jail_to_worktree, read as read_worktree_file,
    rebase as rebase_worktree, rebasing as rebase_in_progress, rename as rename_worktree_file,
    status as worktree_status, write as write_worktree_file,
};
