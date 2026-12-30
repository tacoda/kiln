use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    admin, agent_plugins, agent_run_cancels, agent_runs, agent_skills, auth, branches, build_agent_fixes,
    build_cancels, build_deploy_approvals, builds, change_request_agent_runs, change_request_approvals,
    change_request_closes, change_request_decisions, change_request_diffs, change_request_files, change_request_lands,
    change_request_plans, change_request_presence, change_request_rebases, change_request_reviews, change_requests,
    code, commits, dashboard, environments, history, issue_change_requests, issue_comments, issues, members,
    mirror_syncs, mirrors, notifications, repositories, repository_settings, sample_repository, search, settings,
    workflow_builder, workflow_pauses, workflow_runs, workflows,
};

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/", dashboard::show);
        route.post("/repositories", repositories::store);
        route.post("/sample-repository", sample_repository::store);
        // The static segment wins over the {repository} binding, so the
        // new-repository page must be registered first.
        route.get("/repositories/new", repositories::new);
        route.get("/repositories/{repository}", repositories::show);
        route.get("/repositories/{repository}/history", history::index);

        route.get("/repositories/{repository}/issues", issues::index);
        route.post("/repositories/{repository}/issues", issues::store);
        route.get("/issues/{issue}", issues::show);
        route.put("/issues/{issue}", issues::update);
        route.post("/issues/{issue}/comments", issue_comments::store);
        route.post("/issues/{issue}/change-requests", issue_change_requests::store);

        route.get("/repositories/{repository}/branches/{*branch}", branches::show);
        route.post("/repositories/{repository}/branches", branches::store);
        route.delete("/repositories/{repository}/branches/{*branch}", branches::destroy);
        route.post(
            "/repositories/{repository}/branch-change-requests",
            branches::store_change_request,
        );

        // The read-only code browser: tree and file viewer at a deep-linkable
        // path of the selected ref, plus commit list and commit page.
        route.get("/repositories/{repository}/code", code::root);
        route.get("/repositories/{repository}/code/{*path}", code::show);
        route.get("/repositories/{repository}/commits/{*ref}", commits::index);
        route.get("/repositories/{repository}/commit/{sha}", commits::show);

        route.get("/repositories/{repository}/change-requests", change_requests::index);
        route.post("/repositories/{repository}/change-requests", change_requests::store);
        route.get("/change-requests/{change_request}", change_requests::show);
        route.post("/change-requests/{change_request}/lands", change_request_lands::store);
        route.post(
            "/change-requests/{change_request}/comments",
            issue_comments::store_on_change_request,
        );
        route.post(
            "/change-requests/{change_request}/diff-comments",
            change_request_diffs::store,
        );
        route.post(
            "/change-requests/{change_request}/agent-runs",
            change_request_agent_runs::store,
        );
        route.post(
            "/change-requests/{change_request}/approvals",
            change_request_approvals::store,
        );
        route.post(
            "/change-requests/{change_request}/decisions",
            change_request_decisions::store,
        );
        route.post(
            "/change-requests/{change_request}/reviews",
            change_request_reviews::store,
        );
        route.delete(
            "/change-requests/{change_request}/reviews/{change_request_review_request}",
            change_request_reviews::destroy,
        );
        route.post("/change-requests/{change_request}/closes", change_request_closes::store);
        route.post(
            "/change-requests/{change_request}/rebases",
            change_request_rebases::store,
        );
        route.post(
            "/change-requests/{change_request}/rebases/continue",
            change_request_rebases::continue_rebase,
        );
        route.post(
            "/change-requests/{change_request}/rebases/abort",
            change_request_rebases::abort,
        );

        route.post("/repositories/{repository}/members", members::store);
        route.post("/repositories/{repository}/members/delete", members::destroy);
        route.post("/repositories/{repository}/settings", repository_settings::update);
        route.post(
            "/repositories/{repository}/settings/llm",
            repository_settings::store_llm,
        );
        route.post(
            "/repositories/{repository}/settings/llm/clear",
            repository_settings::clear_llm,
        );
        route.post(
            "/repositories/{repository}/settings/llm/test",
            repository_settings::test_llm,
        );
        route.post("/repositories/{repository}/archive", repository_settings::archive);
        route.post("/repositories/{repository}/unarchive", repository_settings::unarchive);
        route.post("/repositories/{repository}/transfer", repository_settings::transfer);
        route.post("/repositories/{repository}/leave", repository_settings::leave);
        route.post("/repositories/{repository}/delete", repository_settings::destroy);
        route.post("/repositories/{repository}/mirrors", mirrors::store);
        route.post("/repositories/{repository}/mirrors/enable", mirrors::enable);
        route.delete("/repositories/{repository}/mirrors", mirrors::destroy);
        route.post("/repositories/{repository}/mirror-syncs", mirror_syncs::store);
        route.post("/repositories/{repository}/environments", environments::store);
        route.delete("/repositories/{repository}/environments", environments::destroy);
        route.post("/repositories/{repository}/environments/key/add", environments::key_add);
        route.post("/repositories/{repository}/environments/key/set", environments::key_set);
        route.post(
            "/repositories/{repository}/environments/key/delete",
            environments::key_delete,
        );
        route.post("/repositories/{repository}/workflow-runs", workflow_runs::store);
        route.get("/repositories/{repository}/workflows/new", workflow_builder::new);
        route.get(
            "/repositories/{repository}/workflows/edit/{*path}",
            workflow_builder::edit,
        );
        route.post("/repositories/{repository}/workflows", workflow_builder::store);
        // The workflow page is deep-linkable by file path; the wildcard is
        // registered after the static "new" and "edit/..." segments so those
        // keep winning.
        route.get("/repositories/{repository}/workflows/{*path}", workflows::show);
        route.post("/repositories/{repository}/workflows/pause", workflow_pauses::pause);
        route.post("/repositories/{repository}/workflows/resume", workflow_pauses::resume);

        route.get("/builds/{build}", builds::show);
        route.get("/builds/{build}/artifacts/{build_artifact}", builds::artifact);
        route.post("/builds/{build}/re-runs", builds::re_run);
        route.post("/builds/{build}/cancels", build_cancels::store);
        route.post("/builds/{build}/deploy-approvals", build_deploy_approvals::store);
        route.post("/builds/{build}/agent-runs", agent_runs::store);
        route.post("/builds/{build}/agent-fix", build_agent_fixes::store);
        route.get("/sessions", agent_runs::index);
        route.get("/search", search::show);
        route.get("/agent-runs/{agent_run}", agent_runs::show);
        route.post("/agent-runs/{agent_run}/cancels", agent_run_cancels::store);

        route.get("/change-requests/{change_request}/files", change_request_files::show);
        route.get("/change-requests/{change_request}/plan", change_request_plans::show);
        route.get("/change-requests/{change_request}/diff", change_request_diffs::show);
        route.get(
            "/change-requests/{change_request}/files/content",
            change_request_files::content,
        );
        route.get(
            "/change-requests/{change_request}/files/conflict",
            change_request_files::conflict,
        );
        route.post(
            "/change-requests/{change_request}/files/resolve",
            change_request_files::resolve,
        );
        route.post(
            "/change-requests/{change_request}/worktrees",
            change_request_files::recreate,
        );
        route.post(
            "/change-requests/{change_request}/files/console",
            change_request_files::console,
        );
        route.post(
            "/change-requests/{change_request}/files/save",
            change_request_files::save,
        );
        route.post(
            "/change-requests/{change_request}/files/new",
            change_request_files::store,
        );
        route.post(
            "/change-requests/{change_request}/files/delete",
            change_request_files::destroy,
        );
        route.post(
            "/change-requests/{change_request}/files/rename",
            change_request_files::rename,
        );
        route.post(
            "/change-requests/{change_request}/files/commit",
            change_request_files::commit,
        );
        route.post(
            "/change-requests/{change_request}/files/presence",
            change_request_presence::heartbeat,
        );
        route.get(
            "/change-requests/{change_request}/files/presence",
            change_request_presence::index,
        );

        route.get("/settings", settings::show);
        route.get("/admin", admin::show);
        route.post("/admin/invites", admin::store);
        route.post("/admin/invites/{invite}/revoke", admin::revoke);
        route.post("/admin/users/{user}/promote", admin::promote);
        route.post("/admin/users/{user}/demote", admin::demote);
        route.post("/admin/users/{user}/disable", admin::disable);
        route.post("/admin/users/{user}/enable", admin::enable);
        route.post("/admin/users/{user}/reset-password", admin::reset_password);
        route.post("/admin/users/{user}/revoke-tokens", admin::revoke_tokens);
        route.post("/admin/settings", admin::update_settings);
        route.get("/notifications", notifications::index);
        route.post("/notifications/read-all", notifications::read_all);
        route.post("/notifications/{notification}/read", notifications::read);
        route.post("/settings/password", settings::update_password);
        route.post("/settings/notifications", settings::store_notifications);
        route.post("/settings/tokens", settings::store);
        route.post("/settings/llm", settings::store_llm);
        route.post("/settings/llm/test", settings::test_llm);
        route.post("/settings/agents", settings::store_agents);
        route.post("/settings/agent-skills", agent_skills::store);
        route.post("/settings/agent-skills/delete", agent_skills::destroy);
        route.post("/settings/agent-plugins", agent_plugins::store);
        route.post("/settings/agent-plugins/delete", agent_plugins::destroy);
        route.post(
            "/settings/git-source-credentials",
            settings::store_git_source_credential,
        );
        route.post(
            "/settings/git-source-credentials/delete",
            settings::destroy_git_source_credential,
        );

        route.post("/logout", auth::logout);
    });

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.get("/register", auth::show_register);
    });

    route.post("/login", auth::login);
    route.post("/register", auth::register);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<laravel::http::middleware::PreventRequestForgery>();
}
