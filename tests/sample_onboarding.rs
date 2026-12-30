use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, Repository};

mod common;

/// The sample action every first-run surface offers: a labelled form POST to
/// the public sample route. These are the page-prop facts the Dashboard,
/// repository, change-request pages and the command palette render from.
const SAMPLE_ACTION_LABEL: &str = "Try a sample repository";
const SAMPLE_ACTION_METHOD: &str = "post";
const SAMPLE_ACTION_HREF: &str = "/sample-repository";

/// Asserts the sample-action prop at `path` carries the visible label, the
/// POST method and the public sample route, so the surface offers a one-click
/// sample and never a plain navigation.
fn assert_sample_action(page: &laravel::inertia::AssertablePage, path: &str) {
    let action = page.prop(path).unwrap_or_else(|| {
        panic!(
            "the page payload has no `{path}` sample action; its props are: {:?}",
            page.page().props.keys().collect::<Vec<_>>()
        )
    });
    assert_eq!(
        action["label"], SAMPLE_ACTION_LABEL,
        "the sample action reads `Try a sample repository`: {action}"
    );
    assert_eq!(
        action["method"], SAMPLE_ACTION_METHOD,
        "the sample action POSTs instead of navigating: {action}"
    );
    assert_eq!(
        action["href"], SAMPLE_ACTION_HREF,
        "the sample action fires the public sample route: {action}"
    );
}

/// Records a run on a repository's default branch, the way a firing does,
/// without git side effects — the run page reads rows.
async fn record_run(repository: &Repository, trigger: &str) -> laravel::Result<Build> {
    create!(Build {
        repository,
        branch: "main".to_owned(),
        sha: "0123456789abcdef".to_owned(),
        status: BuildStatus::Queued,
        trigger: trigger.to_owned(),
        inputs: None,
    })
    .await
}

/// The command palette is shared with every page, so a fresh user with no
/// repositories still gets the sample action from ⌘K anywhere.
#[laravel::test]
async fn the_command_palette_offers_the_sample_action_on_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = common::fresh_user("Newcomer").await?;

    let page = app
        .get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Dashboard").url("/");
    assert_sample_action(&page, "palette.sample_action");

    Ok(())
}

/// The first-run Dashboard empty state offers the sample action beside New
/// repository, and carries no checklist while the user has no sample
/// repository.
#[laravel::test]
async fn the_dashboard_empty_state_offers_the_sample_action_and_no_checklist_before_a_sample(
    app: Application,
) -> laravel::Result<()> {
    let user = common::fresh_user("Newcomer").await?;

    let page = app
        .get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Dashboard").has_count("repositories", 0);
    assert_sample_action(&page, "sample_action");

    let sample = page
        .prop("sample")
        .expect("the dashboard payload carries the `sample` prop");
    assert!(
        sample.is_null(),
        "with no sample repository yet, `sample` is null so no checklist renders: {sample}"
    );

    Ok(())
}

/// Once the user has a sample repository, the Dashboard carries it so the
/// guided checklist can render there.
#[laravel::test]
async fn the_dashboard_carries_the_sample_repository_for_the_checklist_once_one_exists(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "sample").await?;
    let owner = repository.user().first_or_fail().await?;

    let page = app
        .get("/")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Dashboard");

    let sample = page
        .prop("sample")
        .expect("the dashboard payload carries the `sample` prop");
    assert_eq!(sample["id"], repository.id, "the checklist anchors on the sample repository: {sample}");
    assert_eq!(sample["name"], "sample", "the sample repository is named in the payload: {sample}");
    assert_eq!(
        sample["link"],
        format!("/repositories/{}", repository.id),
        "the checklist links to the sample repository: {sample}"
    );

    Ok(())
}

/// A sample repository's page marks itself and offers the sample action in its
/// runs/workflows/change-request empty states.
#[laravel::test]
async fn the_repository_page_marks_a_sample_repository_and_offers_the_sample_action(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "sample").await?;
    let owner = repository.user().first_or_fail().await?;

    let page = app
        .get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Repositories/Show");
    assert_eq!(
        page.prop("is_sample"),
        Some(&serde_json::json!(true)),
        "a sample-named repository is marked `is_sample` so its empty states and checklist render: {:?}",
        page.page().props.keys().collect::<Vec<_>>()
    );
    assert_sample_action(&page, "sample_action");
    assert_sample_action(&page, "palette.sample_action");

    Ok(())
}

/// An ordinary repository is never marked as a sample, so it never shows the
/// guided checklist.
#[laravel::test]
async fn the_repository_page_never_marks_an_ordinary_repository_as_a_sample(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let page = app
        .get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Repositories/Show");
    assert_eq!(
        page.prop("is_sample"),
        Some(&serde_json::json!(false)),
        "an ordinary repository is not a sample, so no checklist renders for it: {:?}",
        page.page().props.keys().collect::<Vec<_>>()
    );

    Ok(())
}

/// The change-request page's first-run empty state offers the sample action
/// and the next action, and marks the repository when it is a sample.
#[laravel::test]
async fn the_change_request_page_empty_state_offers_the_sample_action_and_marks_a_sample_repository(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "sample").await?;
    let owner = repository.user().first_or_fail().await?;

    let page = app
        .get(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("ChangeRequests/Index")
        .has_count("change_requests", 0);
    assert_sample_action(&page, "sample_action");
    assert_eq!(
        page.prop("is_sample"),
        Some(&serde_json::json!(true)),
        "the sample repository is marked on the change-request page: {:?}",
        page.page().props.keys().collect::<Vec<_>>()
    );

    Ok(())
}

/// A run on a sample repository is marked so its page shows the guided
/// checklist, and the payload carries the change request the checklist's
/// edit-and-land links point at.
#[laravel::test]
async fn the_run_page_marks_a_sample_run_and_carries_the_change_request_for_the_checklist_links(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "sample").await?;
    let owner = repository.user().first_or_fail().await?;

    let run = record_run(&repository, "manual").await?;

    // The checklist's step 1 opens a change request; once one exists its
    // edit-and-land steps link to it.
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "Edit the greeting")])
        .await
        .assert_redirect();
    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .expect("the change request was opened");

    let page = app
        .get(format!("/builds/{}", run.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Builds/Show");
    assert_eq!(
        page.prop("is_sample"),
        Some(&serde_json::json!(true)),
        "a run on a sample repository is marked so the checklist renders on the run page: {:?}",
        page.page().props.keys().collect::<Vec<_>>()
    );

    let sample = page
        .prop("sample")
        .expect("the run page payload carries the `sample` prop for the checklist");
    assert_eq!(
        sample["repository_id"], repository.id,
        "the checklist anchors on the sample repository: {sample}"
    );
    assert_eq!(
        sample["change_request_id"], change_request.id,
        "the checklist's edit-and-land steps link to the repository's change request: {sample}"
    );

    Ok(())
}

/// A run on an ordinary repository is never marked as a sample, so the run
/// page never shows the checklist there.
#[laravel::test]
async fn the_run_page_never_marks_an_ordinary_repository_run(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let run = record_run(&repository, "push").await?;

    let page = app
        .get(format!("/builds/{}", run.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Builds/Show");
    assert_eq!(
        page.prop("is_sample"),
        Some(&serde_json::json!(false)),
        "an ordinary repository's run is not marked, so no checklist renders: {:?}",
        page.page().props.keys().collect::<Vec<_>>()
    );
    assert!(
        page.prop("sample").is_none_or(|sample| sample.is_null()),
        "an ordinary repository's run page carries no sample checklist context: {:?}",
        page.prop("sample")
    );

    Ok(())
}
