use laravel::testing::prelude::*;

use app::models::ChangeRequest;
use app::workflows::definition::{self, WorkflowFile};

mod common;

/// Sample workflows covering every key the structured form must represent:
/// inputs, branch filters, cron, concurrency, the review table, job keys,
/// and run/agent/person steps.
const FULL_SAMPLE: &str = r#"name = "Release"
concurrency = "deploy-production"
on = { push = { branches = ["main", "releases/*"] }, change_request = {}, manual = {}, schedule = { cron = "0 3 * * *" } }

[inputs.target]
type = "choice"
required = true
choices = ["dev", "staging", "prod"]
description = "where to deploy"

[inputs.version]
type = "string"
default = "1.0.0"

[inputs.ratio]
type = "number"

[inputs.dry_run]
type = "boolean"
default = false

[review]
approvals = 2
agent = true

[jobs.fmt]
steps = [{ run = "cargo fmt --check" }]

[jobs.test]
needs = "fmt"
timeout_minutes = 30
outputs = { version = "VERSION" }
artifacts = ["dist", "app.tar.gz"]
steps = [
    { run = "cargo test -- --test-threads=1" },
    { uses = "kiln/agent", with = { prompt = "review the diff", model = "kiln-large", file = true }, required = true },
    { uses = "kiln/person", with = { message = "approve the deploy?", role = "admin" } },
]

[jobs.deploy]
needs = ["test"]
environment = { name = "production" }
environment_vars = "staging"
steps = [{ run = "echo deploying" }]
"#;

const SINGLE_TRIGGER: &str = r#"name = "Push only"
on = "push"

[jobs.build]
steps = [{ run = "echo hi" }]
"#;

const LIST_TRIGGERS: &str = r#"name = "Listed"
on = ["push", "manual"]

[jobs.build]
needs = ""
steps = [{ run = "echo hi" }]
"#;

/// Round-trips one parsed sample through the form model (the JSON the edit
/// page receives) and back to TOML, and asserts the semantics survive.
fn roundtrip(path: &str, text: &str) {
    let first = definition::parse(path, text).expect("sample must parse");

    assert!(
        first.form_unrepresentable().is_none(),
        "sample should be form-representable: {}",
        first.form_unrepresentable().unwrap_or_default()
    );

    let model = serde_json::to_value(&first).expect("model serializes");

    let from_model: WorkflowFile = serde_json::from_value(model.clone()).expect("model deserializes");

    let regenerated = toml::to_string(&from_model).expect("model renders to TOML");

    let third = definition::parse(path, &regenerated).expect("regenerated TOML parses");

    let third_model = serde_json::to_value(&third).expect("reparsed model serializes");

    assert_eq!(
        model, third_model,
        "round-trip changed the workflow model.\noriginal:\n{text}\nregenerated:\n{regenerated}"
    );
}

#[test]
fn the_full_sample_round_trips_through_the_form_model() {
    roundtrip(".kiln/workflows/release.toml", FULL_SAMPLE);
}

#[test]
fn a_single_trigger_round_trips() {
    roundtrip(".kiln/workflows/push.toml", SINGLE_TRIGGER);
}

#[test]
fn a_trigger_list_round_trips() {
    roundtrip(".kiln/workflows/listed.toml", LIST_TRIGGERS);
}

#[test]
fn shapes_the_form_cannot_represent_are_detected() {
    let cases: &[(&str, &str)] = &[
        (
            "unknown uses",
            r#"on = ["push"]
[jobs.build]
steps = [{ uses = "actions/checkout" }]
"#,
        ),
        (
            "step display name",
            r#"on = ["push"]
[jobs.build]
steps = [{ name = "Checkout", uses = "actions/checkout" }]
"#,
        ),
        (
            "job display name",
            r#"on = ["push"]
[jobs.build]
name = "Build everything"
steps = [{ run = "echo hi" }]
"#,
        ),
        (
            "non-slug job key",
            r#"on = ["push"]
[jobs."My_Job"]
steps = [{ run = "echo hi" }]
"#,
        ),
        (
            "run step with required",
            r#"on = ["push"]
[jobs.build]
steps = [{ run = "echo hi", required = true }]
"#,
        ),
        (
            "agent step with an extra with key",
            r#"on = ["push"]
[jobs.build]
steps = [{ uses = "kiln/agent", with = { prompt = "p", timeout = 5 } }]
"#,
        ),
    ];

    for (label, text) in cases {
        let parsed = definition::parse(".kiln/workflows/sample.toml", text).expect("case parses");
        assert!(
            parsed.form_unrepresentable().is_some(),
            "expected {label} to be unrepresentable"
        );
    }
}

#[laravel::test]
async fn the_edit_page_model_regenerates_the_same_workflow_over_http(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/release.toml", FULL_SAMPLE)]).await?;

    let response = app
        .get(format!(
            "/repositories/{}/workflows/edit/.kiln/workflows/release.toml",
            repository.id
        ))
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();
    let model = page
        .page()
        .props
        .get("workflow")
        .cloned()
        .expect("the parsed model prop");

    // The form model regenerates TOML that parses to the very same model.
    let workflow: WorkflowFile = serde_json::from_value(model.clone())?;
    let regenerated = toml::to_string(&workflow)?;
    let reparsed = definition::parse(".kiln/workflows/release.toml", &regenerated)?;
    assert_eq!(serde_json::to_value(&reparsed)?, model);

    // Saving that TOML through the edit path updates the exact file, and the
    // saved bytes parse to the same model again.
    app.post(format!("/repositories/{}/workflows", repository.id))
        .acting_as(&owner)
        .form([("path", ".kiln/workflows/release.toml"), ("toml", regenerated.as_str())])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(change_request.title, "Update workflow: release");

    let files = app::support::workflow_files(repository.id, &change_request.head_branch).await?;
    let saved = files
        .iter()
        .find(|(path, _)| path == ".kiln/workflows/release.toml")
        .expect("the exact file was updated");

    let saved_workflow = definition::parse(".kiln/workflows/release.toml", &saved.1)?;
    assert_eq!(serde_json::to_value(&saved_workflow)?, model);

    Ok(())
}
