mod agent_config;
pub mod artifacts;
mod code_plan;
mod git;
pub mod git_source;
mod git_token;
pub mod notification_preferences;
mod redaction;
mod refusal;
mod shell;
mod worktree;

pub use agent_config::{
    AgentConfig, AgentPlugin, AgentSkill, INTERNAL_TOOLS, McpAuth, McpHeader, McpServer, PluginManifest,
};
pub use artifacts as artifact_store;
pub use notification_preferences::{NotificationCategory, NotificationPreferences};
pub use redaction::{REDACTED, Redactor};
pub use refusal::{Refusal, VersionConflict, refused, version_conflict};
pub use shell::shell;

/// The commit identity for changes an agent files from a `kiln/agent` step:
/// distinct from any person so history shows the agent origin, while the
/// change-request and run linkage on the record ties the commit to the
/// request it belongs to. Browser commits use the signed-in user instead.
pub const AGENT_COMMIT_NAME: &str = "kiln-agent";
pub const AGENT_COMMIT_EMAIL: &str = "agent@kiln.local";

pub use code_plan::{CodePlan, code_plan};
pub(crate) use git::create_repository_locked;
pub use git::{
    BlameAtRef, BlameLine, BlobAtRef, BranchInfo, CommitDetails, CommitInfo, MAX_INLINE_TEXT_BYTES, RefFile,
    RefPathKind, TreeEntry, ahead_behind, attach_duty_worktree, attach_worktree, blame_at_ref, blob_at_ref,
    branch_commits, branch_diff, branch_exists, build_dir, commit_details, commit_diff, commits_touching_path,
    configure_repository, create_branch, create_change_branch, create_repository, default_branch, delete_branch,
    delete_branch_lease, duty_branch, duty_worktree_dir, ensure_repository_dir, files_at_ref, head_commit, head_sha,
    install_default_branch_hook, is_ancestor, list_branches, list_commits, merge_base, merge_dir, raw_blob_at_ref,
    ref_path_kind, remove_duty_worktree, remove_worktree, repository_dir, resolve_branch, resolve_commit,
    seed_repository, seed_sample_repository, set_default_branch, tree_at_ref, update_branch_ref, validate_branch_name,
    validate_ref_name, validate_tree_path, with_repository_creation, workflow_files, worktree_dir,
};
pub use git_source::{
    ImportUrl, clone_install, copy_dir_without_symlinks, credential_env, credential_helper_args,
    ensure_install_dir_within_base, install_staging_dir, normalize_host, parse_import_url, parse_install_source,
    sanitize_error,
};
pub use git_token::{
    authenticate as authenticate_git_token, authenticate_bearer as authenticate_api_token, hash as git_token_hash,
    issue as issue_git_token,
};
pub use worktree::{
    ConflictDetail, ConflictHunk, DiffFile, DiffLine, RESOLUTIONS, abort_rebase as abort_rebase_worktree,
    changed_paths as worktree_changed_paths, commit_as as commit_worktree_as, conflict_detail,
    conflict_side as worktree_conflict_side, conflicts as worktree_conflicts,
    continue_rebase as continue_rebase_worktree, delete as delete_worktree_file, diff as worktree_diff,
    dir as worktree_dir_of, exists as worktree_exists, files as worktree_files, fire_checks as fire_change_checks,
    fire_config_check, forget_file_writer as forget_worktree_file_writer, jail as jail_to_worktree,
    parse_conflict_hunks, parse_diff, read as read_worktree_file, rebase as rebase_worktree,
    rebasing as rebase_in_progress, record_file_writer as record_worktree_file_writer, rename as rename_worktree_file,
    resolve_conflict as resolve_worktree_conflict, resolved_content as resolved_conflict_content,
    status as worktree_status, validate_conflict_path, version_of as version_of_worktree_file, worktree_write_lock,
    write as write_worktree_file,
};
