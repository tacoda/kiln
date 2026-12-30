use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// The persisted pause state of one workflow file in one repository. The
/// row survives restarts and is keyed by (repository, path) — not by file
/// content — so deleting the file leaves a harmless stale row, and re-adding
/// the same path pauses again. While a row exists, push, change request,
/// and schedule firings skip the workflow (no runs, not an error), and a
/// manual run is refused with an explanation.
#[model]
pub struct WorkflowPause {
    pub id: u64,
    pub repository_id: u64,
    pub path: String,
    pub paused_at: Timestamp,
    pub paused_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to(foreign_key = "paused_by")]
    pub actor: BelongsTo<Option<User>>,
}

impl WorkflowPause {
    /// Whether this repository's workflow file is paused right now.
    pub async fn is_paused(repository_id: u64, path: &str) -> laravel::Result<bool> {
        Ok(Self::query()
            .filter(Self::repository_id.eq(repository_id) & Self::path.eq(path))
            .count()
            .await?
            > 0)
    }

    /// Pauses the workflow file, recording who paused it and when, and
    /// appends the pause to the repository's journey. Pausing an already
    /// paused workflow is a no-op that keeps the original row.
    pub async fn pause(repository: &Repository, path: &str, user: &User) -> laravel::Result<WorkflowPause> {
        if let Some(existing) = Self::query()
            .filter(Self::repository_id.eq(repository.id) & Self::path.eq(path))
            .first()
            .await?
        {
            return Ok(existing);
        }

        let pause = create!(WorkflowPause {
            repository,
            path: path.to_owned(),
            paused_at: laravel::now(),
            paused_by: Some(user.id),
        })
        .await?;

        crate::actions::record_journey(
            repository,
            "workflow.paused",
            &format!(
                "{} paused {path} — automatic and manual starts are skipped until it is resumed",
                user.name
            ),
            None,
            None,
            None,
            Some(user),
        )
        .await?;

        Ok(pause)
    }

    /// Resumes the workflow file: the pause row is removed, so starts fire
    /// again, and the resume is appended to the repository's journey.
    pub async fn resume(repository: &Repository, path: &str, user: &User) -> laravel::Result<bool> {
        let Some(pause) = Self::query()
            .filter(Self::repository_id.eq(repository.id) & Self::path.eq(path))
            .first()
            .await?
        else {
            return Ok(false);
        };

        pause.delete().await?;

        crate::actions::record_journey(
            repository,
            "workflow.resumed",
            &format!("{} resumed {path} — starts are allowed again", user.name),
            None,
            None,
            None,
            Some(user),
        )
        .await?;

        Ok(true)
    }
}

#[factory(WorkflowPause)]
pub struct WorkflowPauseFactory;

impl WorkflowPauseFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<WorkflowPause> {
        create!(WorkflowPause {
            repository_id: 1,
            path: ".kiln/workflows/ci.toml".to_owned(),
            paused_at: laravel::now(),
            paused_by: None,
        })
    }
}
