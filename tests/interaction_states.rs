use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

mod common;

/// An action refused on an Inertia visit goes back to the page it was fired
/// from with the reason flashed inline, instead of a full-page error.
#[laravel::test]
async fn a_refused_approval_on_an_inertia_visit_flashes_back_to_the_page(app: Application) -> laravel::Result<()> {
    let (_repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let page = format!("/change-requests/{}", change_request.id);

    // The redirect goes back to the originating page with a 303.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&author)
        .header("X-Inertia", "true")
        .from(&page)
        .await
        .assert_status(303)
        .assert_redirect_to(&page);

    // Following it, the page carries the refusal reason in its flash data.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&author)
        .header("X-Inertia", "true")
        .from(&page)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "error",
            "the author cannot approve their own change — ask another write member to read it",
        );

    // Without the Inertia header the same refusal keeps the dedicated 409 page.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("the author cannot approve their own change");

    Ok(())
}

/// Landing a change request that was already decided flashes the refusal back
/// to its page.
#[laravel::test]
async fn landing_a_decided_change_request_flashes_back(app: Application) -> laravel::Result<()> {
    let (_repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    app.post(format!("/change-requests/{}/closes", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let page = format!("/change-requests/{}", change_request.id);

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .header("X-Inertia", "true")
        .from(&page)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("error", "this change request has already been decided");

    Ok(())
}

/// Dispatching an agent without a connected provider flashes the refusal
/// back to the page the dispatch was fired from.
#[laravel::test]
async fn dispatching_without_a_provider_flashes_back(app: Application) -> laravel::Result<()> {
    let (_repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let page = format!("/change-requests/{}", change_request.id);

    app.post(format!("/change-requests/{}/agent-runs", change_request.id))
        .acting_as(&author)
        .header("X-Inertia", "true")
        .from(&page)
        .form([("prompt", "please review this change")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "error",
            "no LLM provider connected: add one on the settings page or set ANTHROPIC_API_KEY",
        );

    Ok(())
}

/// A save that fails (the worktree is gone after closing) flashes back to the
/// files page instead of navigating to an error page.
#[laravel::test]
async fn a_failed_save_flashes_back_to_the_files_page(app: Application) -> laravel::Result<()> {
    let (_repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    // Closing removes the worktree, so the next save is refused.
    app.post(format!("/change-requests/{}/closes", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let page = format!("/change-requests/{}/files", change_request.id);

    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&author)
        .header("X-Inertia", "true")
        .from(&page)
        .form([("path", "README.md"), ("content", "changed")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "error",
            "this change's worktree is gone — recreate it from the files tab, or close the request",
        );

    Ok(())
}

/// A server failure on an Inertia request renders the error page with the
/// bare reason phrase — the absolute path in the logged detail never reaches
/// the response, even in debug mode.
#[laravel::test]
async fn a_500_on_an_inertia_request_hides_the_absolute_path(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    // A source that looks like a git URL but points at a path that does not
    // exist: the clone error quotes the absolute path.
    let leaked = std::env::temp_dir()
        .join(format!("kiln-500-{}", std::process::id()))
        .join("missing.git");
    let source = leaked.to_string_lossy().into_owned();

    app.post("/settings/agent-skills")
        .acting_as(&user)
        .header("X-Inertia", "true")
        .from("/settings")
        .form([("name", "leak"), ("source", source.as_str())])
        .await
        .assert_status(500)
        .assert_dont_see(&source)
        .assert_see("Internal Server Error");

    Ok(())
}

/// Direct navigation keeps the dedicated error pages: a missing page renders
/// the 404 Error component, not a redirect.
#[laravel::test]
async fn direct_navigation_keeps_the_dedicated_404_page(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.get("/no-such-page")
        .acting_as(&user)
        .header("X-Inertia", "true")
        .await
        .assert_status(404)
        .assert_inertia()
        .component("Error");

    Ok(())
}
