use std::collections::BTreeMap;

use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::{
    AgentRun, AgentSessionLine, AgentStatus, Build, BuildStatus, ChangeRequest, ConsoleRun, Environment, JourneyEvent,
    Membership, Role, User,
};
use app::support;
use app::workflows::AgentSession;

mod common;

/// The known secret value the redaction oracle echoes through every surface.
const CANARY_SECRET: &str = "canary-token-9f8e7d6c";

/// One faked provider response carrying the given content blocks.
fn anthropic_response(blocks: serde_json::Value) -> serde_json::Value {
    let wants_tool = blocks["content"]
        .as_array()
        .is_some_and(|content| content.iter().any(|block| block["type"] == "tool_use"));

    serde_json::json!({
        "id": "msg_1",
        "type": "message",
        "role": "assistant",
        "stop_reason": if wants_tool { "tool_use" } else { "end_turn" },
        "content": blocks["content"],
        "usage": { "input_tokens": 10, "output_tokens": 5 },
    })
}

/// One tool-use block in an assistant message.
fn tool_use(id: &str, name: &str, input: serde_json::Value) -> serde_json::Value {
    serde_json::json!({ "type": "tool_use", "id": id, "name": name, "input": input })
}

/// Seeds a repository whose "production" environment holds the canary secret,
/// through the public environment port.
async fn seed_canary_environment(
    app: &Application,
    repository: &app::models::Repository,
    owner: &User,
) -> laravel::Result<()> {
    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(owner)
        .form([
            ("name", "production"),
            ("variables", &format!("secret:API_TOKEN={CANARY_SECRET}")),
        ])
        .await
        .assert_redirect();

    Ok(())
}

/// Opens a change request on the repository through the public port.
async fn open_change_request(
    app: &Application,
    repository: &app::models::Repository,
    owner: &User,
) -> laravel::Result<ChangeRequest> {
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(owner)
        .form([("title", "Console echo")])
        .await
        .assert_redirect();

    Ok(
        ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
            .await?
            .expect("the change request is open"),
    )
}

/// Runs one console command in the change request's worktree through the
/// public console port and returns the stored run.
async fn run_console_command(
    app: &Application,
    change_request: &ChangeRequest,
    owner: &User,
    command: &str,
) -> laravel::Result<ConsoleRun> {
    app.post(format!("/change-requests/{}/files/console", change_request.id))
        .acting_as(owner)
        .form([("command", command)])
        .await
        .assert_redirect();

    Ok(
        ConsoleRun::first_where(ConsoleRun::change_request_id.eq(change_request.id))
            .await?
            .expect("the console run is stored"),
    )
}

/// Seeds a second account that is a write-role member of `repository` — not
/// its owner, not an admin — the role the admin-only promise refuses.
async fn write_member(repository: &app::models::Repository, name: &str) -> laravel::Result<User> {
    let user = create!(User {
        name: name.to_owned(),
        email: format!("{name}@example.com"),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role: Role::Write,
    })
    .await?;

    Ok(user)
}

#[laravel::test]
async fn a_worktree_command_does_not_inherit_the_app_environment(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "Console environment")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/change-requests/{}/files/console", change_request.id))
        .acting_as(&owner)
        .form([("command", "env")])
        .await
        .assert_redirect();

    let run = ConsoleRun::first_where(ConsoleRun::change_request_id.eq(change_request.id))
        .await?
        .unwrap();

    let output = run.output.unwrap_or_default();

    assert!(!output.contains("APP_KEY="), "APP_KEY leaked: {output}");
    assert!(!output.contains("DATABASE_URL="), "DATABASE_URL leaked: {output}");
    assert!(output.contains("PATH="), "the shell still needs PATH");

    Ok(())
}

#[laravel::test]
async fn a_missing_worktree_renders_a_recoverable_page(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "Missing worktree")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    tokio::fs::remove_dir_all(app::support::worktree_dir_of(&change_request))
        .await
        .ok();

    app.get(format!("/change-requests/{}/files", change_request.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""worktree_missing":true"#);

    Ok(())
}

/// A write-role member posting a new environment is refused with 403: no
/// environment row and no history event may exist afterwards.
#[laravel::test]
async fn a_write_member_cannot_create_an_environment_and_nothing_is_recorded(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let member = write_member(&repository, "Abigail").await?;

    let environments_before = Environment::query()
        .filter(Environment::repository_id.eq(repository.id))
        .count()
        .await?;
    let events_before = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .count()
        .await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&member)
        .form([
            ("name", "production"),
            ("variables", "secret:API_KEY=hunter2\nDEPLOY_HOST=target.example"),
        ])
        .await
        .assert_forbidden();

    assert_eq!(
        Environment::query()
            .filter(Environment::repository_id.eq(repository.id))
            .count()
            .await?,
        environments_before,
        "a refused create must leave no environment row behind (expected {environments_before} rows, found a different count)"
    );
    assert_eq!(
        JourneyEvent::query()
            .filter(JourneyEvent::repository_id.eq(repository.id))
            .count()
            .await?,
        events_before,
        "a refused create must record no history event (expected {events_before} events, found a different count)"
    );

    Ok(())
}

/// A write-role member retiring an existing environment is refused with 403:
/// the environment and its variables stay exactly as they were, and no new
/// history event is recorded.
#[laravel::test]
async fn a_write_member_cannot_retire_an_environment_and_the_target_stays_on_record(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("variables", "DEPLOY_HOST=target.example")])
        .await
        .assert_redirect();

    let member = write_member(&repository, "Abigail").await?;

    let events_before = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .count()
        .await?;

    app.delete(format!("/repositories/{}/environments", repository.id))
        .acting_as(&member)
        .form([("name", "production")])
        .await
        .assert_forbidden();

    let environment = Environment::first_where(Environment::repository_id.eq(repository.id))
        .await?
        .expect("a refused retire must not delete the environment row");

    assert_eq!(environment.name, "production", "the environment keeps its name");

    let entries = environment.entries();
    let names: Vec<&str> = entries.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(
        names,
        ["DEPLOY_HOST"],
        "a refused retire must leave every stored variable untouched"
    );

    assert_eq!(
        JourneyEvent::query()
            .filter(JourneyEvent::repository_id.eq(repository.id))
            .count()
            .await?,
        events_before,
        "a refused retire must record no history event (expected {events_before} events, found a different count)"
    );

    Ok(())
}

/// A write-role member opening the repository page and the workflow builder
/// is offered neither the deploy-target controls nor the deploy-gate field:
/// the page data the controls are keyed on says `can_write` true but
/// `can_admin` false, while the owner's pages say `can_admin` true.
#[laravel::test]
async fn a_write_member_is_not_offered_the_deploy_target_or_deploy_gate_controls(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;
    let member = write_member(&repository, "Abigail").await?;

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Show")
        .equals("can_write", true)
        .equals("can_admin", false);

    app.get(format!("/repositories/{}/workflows/new", repository.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Workflows/New")
        .equals("can_admin", false);

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Show")
        .equals("can_admin", true);

    app.get(format!("/repositories/{}/workflows/new", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Workflows/New")
        .equals("can_admin", true);

    Ok(())
}

/// The environment's stored entries as a name -> (value, secret flag) map,
/// read through the model's decrypted view of the blob.
fn entry_map(environment: &Environment) -> BTreeMap<String, (String, bool)> {
    environment
        .entries()
        .into_iter()
        .map(|(name, value, secret)| (name, (value, secret)))
        .collect()
}

/// The decrypted stored blob, read through the model's decrypted view.
fn stored_blob(environment: &Environment) -> String {
    environment.variables.as_ref().to_owned()
}

async fn environment_named(repository: &app::models::Repository, name: &str) -> laravel::Result<Environment> {
    Ok(
        Environment::first_where(Environment::repository_id.eq(repository.id) & Environment::name.eq(name))
            .await?
            .expect("the environment stays on record"),
    )
}

/// Seeds a deploy target holding two keys — one plain, one secret — through
/// the public create port.
async fn seed_two_key_environment(
    app: &laravel::Application,
    repository: &app::models::Repository,
    owner: &User,
) -> laravel::Result<()> {
    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(owner)
        .form([
            ("name", "production"),
            (
                "variables",
                "DEPLOY_HOST=host-nine.example\nsecret:API_TOKEN=token-nine",
            ),
        ])
        .await
        .assert_redirect();

    Ok(())
}

fn blob_json(environment: &Environment) -> laravel::Result<serde_json::Value> {
    serde_json::from_str(environment.variables.as_ref()).map_err(|error| laravel::Error::msg(error.to_string()))
}

/// L1: posting one key to an existing environment merges it server-side —
/// every other key keeps its exact value and secret flag, the posted key is
/// added, and the stored blob stays one encrypted JSON object written in the
/// per-key object form.
#[laravel::test]
async fn a_merge_of_one_posted_key_keeps_every_other_key(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    let before = entry_map(&environment_named(&repository, "production").await?);

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("variables", "REGION=eu-west-1")])
        .await
        .assert_redirect();

    let environment = environment_named(&repository, "production").await?;
    let after = entry_map(&environment);

    assert_eq!(
        after.get("DEPLOY_HOST"),
        before.get("DEPLOY_HOST"),
        "merging one key must leave the plain sibling's value and flag untouched (before {before:?}, after {after:?})"
    );
    assert_eq!(
        after.get("API_TOKEN"),
        before.get("API_TOKEN"),
        "merging one key must leave the secret sibling's value and flag untouched (before {before:?}, after {after:?})"
    );
    assert_eq!(
        after.get("REGION"),
        Some(&("eu-west-1".to_owned(), false)),
        "the posted key is added with its value and non-secret flag"
    );
    assert_eq!(
        after.len(),
        3,
        "exactly the posted key is added, nothing else appears or disappears: {after:?}"
    );

    let blob = blob_json(&environment)?;
    let object = blob
        .as_object()
        .expect("the stored blob stays one encrypted JSON object, not a replaced or split payload");
    assert_eq!(
        object.len(),
        3,
        "the single JSON object holds all three keys: {object:?}"
    );
    for (name, entry) in object {
        assert!(
            entry.get("value").and_then(|value| value.as_str()).is_some(),
            "key {name} is written in the object form carrying its value"
        );
        assert!(
            entry.get("secret").and_then(|flag| flag.as_bool()).is_some(),
            "key {name} is written in the object form carrying its secret flag"
        );
    }

    Ok(())
}

/// L1 (empty value submit): submitting an empty value is a no-op — the
/// response succeeds and the stored blob is identical afterwards, so a blank
/// save can never wipe the existing keys.
#[laravel::test]
async fn an_empty_merge_submit_changes_nothing(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    let before_environment = environment_named(&repository, "production").await?;
    let blob_before = stored_blob(&before_environment);
    let entries_before = entry_map(&before_environment);

    for empty_submit in ["", "REGION="] {
        app.post(format!("/repositories/{}/environments", repository.id))
            .acting_as(&owner)
            .form([("name", "production"), ("variables", empty_submit)])
            .await
            .assert_redirect();

        let environment = environment_named(&repository, "production").await?;
        assert_eq!(
            stored_blob(&environment),
            blob_before,
            "an empty submit ({empty_submit:?}) must not rewrite the stored blob"
        );
        assert_eq!(
            entry_map(&environment),
            entries_before,
            "an empty submit ({empty_submit:?}) must not change any stored key"
        );
    }

    Ok(())
}

/// L4 (refuse side): a key name outside the env-var format — or longer than
/// 64 characters — is refused with a reason and leaves the stored blob
/// byte-identical.
#[laravel::test]
async fn a_merge_refuses_key_names_outside_the_env_var_format(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    let before_environment = environment_named(&repository, "production").await?;
    let blob_before = stored_blob(&before_environment);
    let entries_before = entry_map(&before_environment);

    let sixty_five_chars = "A".repeat(65);
    for invalid_name in ["A-B", "1A", "has space", sixty_five_chars.as_str()] {
        let variables = format!("{invalid_name}=refused-value");
        app.post(format!("/repositories/{}/environments", repository.id))
            .acting_as(&owner)
            .form(vec![
                ("name".to_owned(), "production".to_owned()),
                ("variables".to_owned(), variables),
            ])
            .await
            .assert_status(409);

        let environment = environment_named(&repository, "production").await?;
        assert_eq!(
            stored_blob(&environment),
            blob_before,
            "a refused name ({invalid_name:?}) must leave the stored blob byte-identical"
        );
        assert_eq!(
            entry_map(&environment),
            entries_before,
            "a refused name ({invalid_name:?}) must leave every stored key untouched"
        );
    }

    Ok(())
}

/// L4 (accept side): names in the env-var format — including an underscore
/// first and the full 64 characters — are accepted and stored under their
/// exact name.
#[laravel::test]
async fn a_merge_accepts_names_in_the_env_var_format(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "staging")])
        .await
        .assert_redirect();

    let sixty_four_chars = "B".repeat(64);
    let variables = format!("FOO=one\n_X1=two\n{sixty_four_chars}=three");
    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form(vec![
            ("name".to_owned(), "staging".to_owned()),
            ("variables".to_owned(), variables),
        ])
        .await
        .assert_redirect();

    let entries = entry_map(&environment_named(&repository, "staging").await?);
    assert_eq!(entries.get("FOO"), Some(&("one".to_owned(), false)));
    assert_eq!(entries.get("_X1"), Some(&("two".to_owned(), false)));
    assert_eq!(entries.get(&sixty_four_chars), Some(&("three".to_owned(), false)));
    assert_eq!(entries.len(), 3, "all three valid names are stored: {entries:?}");

    Ok(())
}

/// L1 (duplicate on add): adding a key whose name already exists in the
/// environment is refused with a reason, and the stored blob stays
/// byte-identical.
#[laravel::test]
async fn a_merge_refuses_adding_a_key_that_already_exists(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    let before_environment = environment_named(&repository, "production").await?;
    let blob_before = stored_blob(&before_environment);
    let entries_before = entry_map(&before_environment);

    app.post(format!("/repositories/{}/environments/key/add", repository.id))
        .acting_as(&owner)
        .form([
            ("name", "production"),
            ("key", "DEPLOY_HOST"),
            ("value", "other.example"),
        ])
        .await
        .assert_status(409);

    let environment = environment_named(&repository, "production").await?;
    assert_eq!(
        stored_blob(&environment),
        blob_before,
        "a duplicate add must leave the stored blob byte-identical"
    );
    assert_eq!(
        entry_map(&environment),
        entries_before,
        "a duplicate add must not rotate or remove the existing key"
    );

    Ok(())
}

/// L1 (set/rotate): rotating one key changes only that key's value — its
/// secret flag and every sibling key stay exactly as they were.
#[laravel::test]
async fn a_merge_rotates_only_the_posted_key(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("variables", "secret:API_TOKEN=token-rotated")])
        .await
        .assert_redirect();

    let entries = entry_map(&environment_named(&repository, "production").await?);
    assert_eq!(
        entries.get("API_TOKEN"),
        Some(&("token-rotated".to_owned(), true)),
        "the posted key is rotated and keeps its secret flag: {entries:?}"
    );
    assert_eq!(
        entries.get("DEPLOY_HOST"),
        Some(&("host-nine.example".to_owned(), false)),
        "the sibling key survives the rotation untouched: {entries:?}"
    );
    assert_eq!(
        entries.len(),
        2,
        "rotating one key neither adds nor removes keys: {entries:?}"
    );

    Ok(())
}

/// L1 (delete one key): deleting a key removes only that key; every other
/// entry stays exactly as it was.
#[laravel::test]
async fn a_merge_deletes_only_the_named_key(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    app.post(format!("/repositories/{}/environments/key/delete", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("key", "DEPLOY_HOST")])
        .await
        .assert_redirect();

    let entries = entry_map(&environment_named(&repository, "production").await?);
    assert!(
        !entries.contains_key("DEPLOY_HOST"),
        "the named key is deleted: {entries:?}"
    );
    assert_eq!(
        entries.get("API_TOKEN"),
        Some(&("token-nine".to_owned(), true)),
        "the sibling key survives the delete untouched: {entries:?}"
    );
    assert_eq!(
        entries.len(),
        1,
        "deleting one key removes exactly that key: {entries:?}"
    );

    Ok(())
}

/// L3/K2 (legacy plain-string row): a row stored in the older string form
/// stays readable — its names still decide the secret flag — and merging one
/// key into it keeps the legacy entries exactly, while the stored blob
/// remains one encrypted JSON object.
#[laravel::test]
async fn a_merge_keeps_a_legacy_plain_row_readable(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    // Fixture state: an older row whose blob is a plain string map.
    create!(Environment {
        repository_id: repository.id,
        name: "legacy".to_owned(),
        variables: r#"{"OLD_TOKEN":"legacy-token","PLAIN_HOST":"legacy-host"}"#.to_owned(),
    })
    .await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "legacy"), ("variables", "NEW_FIELD=new-value")])
        .await
        .assert_redirect();

    let environment = environment_named(&repository, "legacy").await?;
    let entries = entry_map(&environment);
    assert_eq!(
        entries.get("OLD_TOKEN"),
        Some(&("legacy-token".to_owned(), true)),
        "the legacy row still decodes, and its name still marks it secret: {entries:?}"
    );
    assert_eq!(
        entries.get("PLAIN_HOST"),
        Some(&("legacy-host".to_owned(), false)),
        "the legacy plain entry survives the merge untouched: {entries:?}"
    );
    assert_eq!(entries.get("NEW_FIELD"), Some(&("new-value".to_owned(), false)));
    assert_eq!(
        entries.len(),
        3,
        "the merge adds only the posted key to the legacy row: {entries:?}"
    );

    let blob = blob_json(&environment)?;
    assert!(
        blob.is_object(),
        "the stored blob stays one encrypted JSON object after merging a legacy row: {blob}"
    );

    Ok(())
}

/// D6: two concurrent key posts to the same environment serialize — no
/// update is lost and the pre-existing keys survive both posts.
#[laravel::test]
async fn concurrent_merges_lose_no_key(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    let one = app
        .post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("variables", "ALPHA=a-value")]);
    let two = app
        .post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("variables", "BETA=b-value")]);

    let (response_one, response_two) = tokio::join!(async { one.await }, async { two.await });
    response_one.assert_redirect();
    response_two.assert_redirect();

    let entries = entry_map(&environment_named(&repository, "production").await?);
    assert_eq!(
        entries.get("ALPHA"),
        Some(&("a-value".to_owned(), false)),
        "the first concurrent post is not lost: {entries:?}"
    );
    assert_eq!(
        entries.get("BETA"),
        Some(&("b-value".to_owned(), false)),
        "the second concurrent post is not lost: {entries:?}"
    );
    assert_eq!(
        entries.get("DEPLOY_HOST"),
        Some(&("host-nine.example".to_owned(), false)),
        "the pre-existing plain key survives both posts: {entries:?}"
    );
    assert_eq!(
        entries.get("API_TOKEN"),
        Some(&("token-nine".to_owned(), true)),
        "the pre-existing secret key survives both posts: {entries:?}"
    );
    assert_eq!(
        entries.len(),
        4,
        "both posts land alongside the original keys: {entries:?}"
    );

    Ok(())
}

/// K6: the per-key endpoints authorize admin server-side like every other
/// environment mutation — a write member gets 403, the stored blob is
/// unchanged, and no history event is recorded.
#[laravel::test]
async fn a_write_member_cannot_merge_a_key_and_nothing_is_recorded(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    let member = write_member(&repository, "Abigail").await?;

    let before_environment = environment_named(&repository, "production").await?;
    let blob_before = stored_blob(&before_environment);
    let entries_before = entry_map(&before_environment);
    let events_before = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .count()
        .await?;

    app.post(format!("/repositories/{}/environments/key/add", repository.id))
        .acting_as(&member)
        .form([("name", "production"), ("key", "SNEAKY"), ("value", "sneaky-value")])
        .await
        .assert_forbidden();

    let environment = environment_named(&repository, "production").await?;
    assert_eq!(
        stored_blob(&environment),
        blob_before,
        "a refused key add must leave the stored blob byte-identical"
    );
    assert_eq!(
        entry_map(&environment),
        entries_before,
        "a refused key add must not store the member's key"
    );
    assert_eq!(
        JourneyEvent::query()
            .filter(JourneyEvent::repository_id.eq(repository.id))
            .count()
            .await?,
        events_before,
        "a refused key add must record no history event (expected {events_before} events, found a different count)"
    );

    Ok(())
}

/// T7: no serialization path emits the stored variables — the model's
/// serialization skips them, and the repository page response never contains
/// a stored value.
#[laravel::test]
async fn serialization_never_emits_the_stored_values(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    let environment = environment_named(&repository, "production").await?;
    let serialized = serde_json::to_value(&environment).map_err(|error| laravel::Error::msg(error.to_string()))?;
    assert!(
        serialized.get("variables").is_none(),
        "the stored variables are skipped by serialization: {serialized}"
    );
    assert!(
        !serialized.to_string().contains("token-nine"),
        "no serialized form carries a stored value: {serialized}"
    );

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_dont_see("token-nine")
        .assert_dont_see("host-nine.example");

    Ok(())
}

/// T7/D4: the page's environment data lists each key's name (with its
/// secret/plain flag) but never its value — values are write-only.
#[laravel::test]
async fn serialization_lists_key_names_and_flags_but_never_values(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_two_key_environment(&app, &repository, &owner).await?;

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("DEPLOY_HOST")
        .assert_see("API_TOKEN")
        .assert_dont_see("token-nine")
        .assert_dont_see("host-nine.example");

    Ok(())
}

/// T2 (console surface): a known secret echoed through a console command is
/// stored masked on the console row — command and output — and in the history
/// summary, and never reaches the files page or the history page.
#[laravel::test]
async fn redaction_masks_a_known_secret_echoed_through_a_console_command(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_canary_environment(&app, &repository, &owner).await?;

    let change_request = open_change_request(&app, &repository, &owner).await?;
    let run = run_console_command(&app, &change_request, &owner, &format!("echo {CANARY_SECRET}")).await?;

    let output = run.output.clone().unwrap_or_default();
    assert!(
        output.contains("[redacted]"),
        "the echoed secret is masked in the stored output: {output}"
    );
    assert!(
        !output.contains(CANARY_SECRET),
        "the raw secret is absent from the stored output: {output}"
    );
    assert!(
        !run.command.contains(CANARY_SECRET),
        "the raw secret is absent from the stored command: {}",
        run.command
    );

    let events = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .get()
        .await?;
    assert!(!events.is_empty(), "the console run lands on the history");
    for event in &events {
        assert!(
            !event.summary.contains(CANARY_SECRET),
            "the raw secret is absent from history summary {}: {}",
            event.id,
            event.summary
        );
    }
    assert!(
        events.iter().any(|event| event.summary.contains("[redacted]")),
        "the console history entry shows the mask: {:?}",
        events.iter().map(|event| event.summary.clone()).collect::<Vec<_>>()
    );

    app.get(format!("/change-requests/{}/files", change_request.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_dont_see(CANARY_SECRET);

    app.get(format!("/repositories/{}/history", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_dont_see(CANARY_SECRET);

    Ok(())
}

/// T2 (console insert-time): the console POST stores the command already
/// masked on the console run row at insert — before any job runs — so the
/// raw value is never at rest in the row, and the files page never shows it.
#[laravel::test]
async fn redaction_masks_the_console_command_at_insert_before_any_job_runs(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_canary_environment(&app, &repository, &owner).await?;

    let change_request = open_change_request(&app, &repository, &owner).await?;

    // The queue is faked, so the console job is recorded but never runs: the
    // stored row read below is exactly what the POST handler inserted.
    let queue = laravel::queue::fake();

    let command = format!("echo {CANARY_SECRET}");
    app.post(format!("/change-requests/{}/files/console", change_request.id))
        .acting_as(&owner)
        .form([("command", command.as_str())])
        .await
        .assert_redirect();

    queue.assert_pushed::<app::jobs::ConsoleRunJob>();

    let run = ConsoleRun::first_where(ConsoleRun::change_request_id.eq(change_request.id))
        .await?
        .expect("the console run is stored");
    assert!(
        !run.command.contains(CANARY_SECRET),
        "the raw secret is absent from the stored command before any job runs: {}",
        run.command
    );
    assert!(
        run.command.contains("[redacted]"),
        "the stored command is masked at insert time: {}",
        run.command
    );

    app.get(format!("/change-requests/{}/files", change_request.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_dont_see(CANARY_SECRET);

    Ok(())
}

/// T2 (agent surface): a known secret echoed through an agent tool result is
/// masked in every stored session line and in the stored run result, and
/// never reaches the session page.
#[laravel::test]
async fn redaction_masks_a_known_secret_echoed_through_an_agent_tool_result(app: Application) -> laravel::Result<()> {
    let (repository, sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_canary_environment(&app, &repository, &owner).await?;

    // Fixture state: a connected provider, like the agent tests seed it.
    let mut owner = owner;
    update!(owner {
        llm_provider: Some("anthropic".to_owned()),
        llm_api_key: "sk-oracle-fixture-key-1a2b3c",
    })
    .await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha,
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    // The secret sits in the run's checked-out source; the agent's command
    // echoes it back as a tool result, and its final answer repeats it.
    tokio::fs::create_dir_all(support::build_dir(build.id)).await?;
    tokio::fs::write(
        format!("{}/canary.txt", support::build_dir(build.id)),
        format!("{CANARY_SECRET}\n"),
    )
    .await?;

    let agent_run = create!(AgentRun {
        user: &owner,
        repository: &repository,
        build: &build,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "Read canary.txt and report what you find.".to_owned(),
        status: AgentStatus::Running,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    let http = laravel::http::client::fake().with(
        "api.anthropic.com/*",
        laravel::http::client::sequence()
            .push(anthropic_response(serde_json::json!({ "content": [tool_use(
                "tool_1",
                "run_command",
                serde_json::json!({ "command": "cat canary.txt" }),
            )] })))
            .push(anthropic_response(serde_json::json!({ "content": [
                { "type": "text", "text": format!("the file holds {CANARY_SECRET}") },
            ] }))),
    );

    let run = app
        .workflow(AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;
    run.assert_completed();

    let lines = AgentSessionLine::query()
        .filter(AgentSessionLine::agent_run_id.eq(agent_run.id))
        .get()
        .await?;
    assert!(!lines.is_empty(), "the session lines are stored");
    for line in &lines {
        assert!(
            !line.content.contains(CANARY_SECRET),
            "the raw secret is absent from session line {}: {}",
            line.id,
            line.content
        );
    }
    let joined = lines
        .iter()
        .map(|line| line.content.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        joined.contains("[redacted]"),
        "the tool result and the answer are masked in the stored lines: {joined}"
    );

    let agent_run = AgentRun::find_or_fail(agent_run.id).await?;
    let result = agent_run.result.clone().unwrap_or_default();
    assert!(
        !result.contains(CANARY_SECRET),
        "the raw secret is absent from the stored result: {result}"
    );
    assert!(result.contains("[redacted]"), "the stored result is masked: {result}");

    app.get(format!("/agent-runs/{}", agent_run.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_dont_see(CANARY_SECRET);

    let _ = http;

    Ok(())
}

/// T2 (search surface): a known secret echoed through a console command never
/// appears in a search result — the excerpt shows the mask instead.
#[laravel::test]
async fn redaction_masks_a_known_secret_in_search_results(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_canary_environment(&app, &repository, &owner).await?;

    let change_request = open_change_request(&app, &repository, &owner).await?;
    run_console_command(&app, &change_request, &owner, &format!("echo marker {CANARY_SECRET}")).await?;

    app.get("/search?q=marker")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("[redacted]")
        .assert_dont_see(CANARY_SECRET);

    Ok(())
}

/// T2 (search defense in depth): even a row written before redaction existed —
/// still holding the raw value — comes back through search with the excerpt
/// masked.
#[laravel::test]
async fn redaction_re_masks_a_legacy_unmasked_row_in_search_excerpts(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_canary_environment(&app, &repository, &owner).await?;

    let change_request = open_change_request(&app, &repository, &owner).await?;

    // Fixture state: a console row stored before masking existed, holding the
    // raw value in its output.
    create!(ConsoleRun {
        change_request: &change_request,
        user: &owner,
        command: "legacy command".to_owned(),
        output: Some(format!("legacy log line with {CANARY_SECRET} inside")),
        status: "succeeded".to_owned(),
    })
    .await?;

    app.get("/search?q=legacy")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("[redacted]")
        .assert_dont_see(CANARY_SECRET);

    Ok(())
}

/// T2 (credential classes): the environment secret, the mirror token (through
/// the public mirror port) and the configured provider key are all masked when
/// echoed through a console command.
#[laravel::test]
async fn redaction_masks_mirror_and_provider_tokens_echoed_through_a_console_command(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_canary_environment(&app, &repository, &owner).await?;

    // The mirror token, through the public mirror port.
    app.post(format!("/repositories/{}/mirrors", repository.id))
        .acting_as(&owner)
        .form([
            ("forge", "github"),
            ("remote", "example.com/owner/repo"),
            ("token", "mirror-token-4d3c2b1a"),
        ])
        .await
        .assert_redirect();

    // Fixture state: the provider key configured on the dispatching account.
    let mut owner = owner;
    update!(owner {
        llm_provider: Some("anthropic".to_owned()),
        llm_api_key: "sk-ant-provider-key-7d6c5b4a",
    })
    .await?;

    let change_request = open_change_request(&app, &repository, &owner).await?;
    let run = run_console_command(
        &app,
        &change_request,
        &owner,
        &format!("echo {CANARY_SECRET} mirror-token-4d3c2b1a sk-ant-provider-key-7d6c5b4a"),
    )
    .await?;

    let output = run.output.clone().unwrap_or_default();
    for secret in [CANARY_SECRET, "mirror-token-4d3c2b1a", "sk-ant-provider-key-7d6c5b4a"] {
        assert!(
            !output.contains(secret),
            "the raw value {secret:?} is absent from the console output: {output}"
        );
    }
    assert_eq!(
        output.matches("[redacted]").count(),
        3,
        "each echoed credential is masked exactly once: {output}"
    );

    Ok(())
}

/// K4 (short value): a secret value shorter than four bytes is never used as
/// a mask needle, so echoing it leaves the surrounding text intact instead of
/// blanketing it.
#[laravel::test]
async fn redaction_keeps_a_short_secret_value_from_blanketing_the_text(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("variables", "secret:TINY=abc")])
        .await
        .assert_redirect();

    let change_request = open_change_request(&app, &repository, &owner).await?;
    let run = run_console_command(&app, &change_request, &owner, "echo abc and ordinary words").await?;

    let output = run.output.clone().unwrap_or_default();
    assert!(
        output.contains("abc and ordinary words"),
        "a three-byte secret value is never a mask needle, so the text survives: {output}"
    );
    assert!(!output.contains("[redacted]"), "no blanket masking happened: {output}");

    Ok(())
}

/// K4 (empty value): an empty secret value is never used as a mask needle —
/// ordinary output stays exactly as it was instead of being blanked.
#[laravel::test]
async fn redaction_treats_an_empty_secret_value_as_no_needle(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    // Fixture state: a legacy row holding an empty secret value.
    create!(Environment {
        repository_id: repository.id,
        name: "legacy-empty".to_owned(),
        variables: r#"{"EMPTY_TOKEN":{"value":"","secret":true}}"#.to_owned(),
    })
    .await?;

    let change_request = open_change_request(&app, &repository, &owner).await?;
    let run = run_console_command(&app, &change_request, &owner, "echo ordinary output line").await?;

    let output = run.output.clone().unwrap_or_default();
    assert!(
        output.contains("ordinary output line"),
        "the ordinary text survives: {output}"
    );
    assert!(
        !output.contains("[redacted]"),
        "an empty secret value blankets nothing: {output}"
    );

    Ok(())
}

/// T2 (git tokens): a minted git access token exists raw only in its one-shot
/// flash — the account stores only its SHA-256, and no log or history
/// surface ever holds the raw token.
#[laravel::test]
async fn redaction_never_stores_a_git_token_raw(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let minted = app.post("/settings/tokens").acting_as(&owner).await;
    minted.assert_redirect();

    let mut token = String::new();
    minted.assert_session_where("git_token", |value: String| {
        token = value.clone();
        value.starts_with("kiln_")
    });
    assert!(!token.is_empty(), "the one-shot flash carries the token");

    let user = User::find_or_fail(owner.id).await?;
    assert_eq!(
        user.git_token_hash,
        Some(support::git_token_hash(&token)),
        "the account stores only the token's hash, never the raw value"
    );

    // Ordinary activity afterwards: a console command and its history entry.
    let change_request = open_change_request(&app, &repository, &owner).await?;
    run_console_command(&app, &change_request, &owner, "echo ordinary console line").await?;

    let runs = ConsoleRun::query()
        .filter(ConsoleRun::change_request_id.eq(change_request.id))
        .get()
        .await?;
    for run in &runs {
        assert!(
            !run.command.contains(&token) && !run.output.clone().unwrap_or_default().contains(&token),
            "the raw git token is absent from console run {}: {} / {:?}",
            run.id,
            run.command,
            run.output
        );
    }

    let events = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .get()
        .await?;
    for event in &events {
        assert!(
            !event.summary.contains(&token),
            "the raw git token is absent from history summary {}: {}",
            event.id,
            event.summary
        );
    }

    Ok(())
}

/// E3/T2 (refusal surface): a refused variables submit whose malformed line
/// quotes a current secret value never reflects the raw value in the 409
/// response — the error message shows [redacted] where the value was — and the
/// stored blob stays untouched.
#[laravel::test]
async fn redaction_masks_a_known_secret_in_a_refused_variables_submit(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_canary_environment(&app, &repository, &owner).await?;

    let before = entry_map(&environment_named(&repository, "production").await?);

    // One line with no '=' and one with an invalid key name, both quoting the
    // canary secret in the refused input.
    for variables in [
        format!("NOEQUALS-{CANARY_SECRET}"),
        format!("BAD-NAME-{CANARY_SECRET}=x"),
    ] {
        app.post(format!("/repositories/{}/environments", repository.id))
            .acting_as(&owner)
            .form(vec![
                ("name".to_owned(), "production".to_owned()),
                ("variables".to_owned(), variables),
            ])
            .await
            .assert_status(409)
            .assert_see("[redacted]")
            .assert_dont_see(CANARY_SECRET);
    }

    let after = entry_map(&environment_named(&repository, "production").await?);
    assert_eq!(
        after, before,
        "a refused submit leaves every stored key untouched: {after:?}"
    );

    Ok(())
}

/// E3/T2 (per-key refusal surface): the add and set key endpoints refuse an
/// invalid key name quoting a current secret value without reflecting the raw
/// value in the 409 response — the error message shows [redacted] — and the
/// stored blob stays untouched.
#[laravel::test]
async fn redaction_masks_a_known_secret_in_a_refused_per_key_submit(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    seed_canary_environment(&app, &repository, &owner).await?;

    let before = entry_map(&environment_named(&repository, "production").await?);
    let bad_key = format!("BAD-NAME-{CANARY_SECRET}");

    for endpoint in ["key/add", "key/set"] {
        app.post(format!("/repositories/{}/environments/{endpoint}", repository.id))
            .acting_as(&owner)
            .form(vec![
                ("name".to_owned(), "production".to_owned()),
                ("key".to_owned(), bad_key.clone()),
                ("value".to_owned(), "some-value".to_owned()),
            ])
            .await
            .assert_status(409)
            .assert_see("[redacted]")
            .assert_dont_see(CANARY_SECRET);
    }

    let after = entry_map(&environment_named(&repository, "production").await?);
    assert_eq!(
        after, before,
        "a refused key submit leaves every stored key untouched: {after:?}"
    );

    Ok(())
}
