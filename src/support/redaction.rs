use crate::models::{Build, BuildOutput, Environment, Mirror, Repository, User};

/// The token a masked needle becomes.
pub const REDACTED: &str = "[redacted]";

/// The shortest needle the redactor ever uses (K4/D8): a shorter or empty
/// secret value would mask ordinary text — an empty needle would blank the
/// whole string — so such values are never needles.
const MIN_NEEDLE_BYTES: usize = 4;

/// Masks a repository's secret values in any text before the text is
/// persisted or returned: build-step logs, console output, agent session
/// lines, search excerpts, stored error strings and journey summaries.
///
/// Built from the repository's secret-value list (D7); every surface that
/// stores or sends command/tool/log text applies it before storing and
/// before broadcasting or returning (D2).
#[derive(Clone, Debug, Default)]
pub struct Redactor {
    /// The needles, longest first, so a longer needle wins over a shorter
    /// one it contains.
    needles: Vec<String>,
}

impl Redactor {
    /// Builds a redactor from candidate secret values: needles shorter than
    /// four bytes (empty included) are dropped, the rest sort longest-first.
    pub fn new(values: Vec<String>) -> Redactor {
        let mut needles: Vec<String> = values
            .into_iter()
            .filter(|value| value.len() >= MIN_NEEDLE_BYTES)
            .collect();

        needles.sort_by_key(|needle| std::cmp::Reverse(needle.len()));

        Redactor { needles }
    }

    /// Replaces every needle in `text` with `[redacted]`.
    pub fn mask(&self, text: &str) -> String {
        let mut masked = text.to_owned();

        for needle in &self.needles {
            masked = masked.replace(needle.as_str(), REDACTED);
        }

        masked
    }

    /// The secret values of one repository's every execution context (D7):
    /// every environment's secret-flagged values, the secret-looking needs
    /// outputs of the repository's firings, the decrypted mirror tokens, and
    /// the configured provider keys — the accounts party to the repository
    /// plus the instance's `ANTHROPIC_API_KEY`. Git access tokens are stored
    /// only as SHA-256 (support/git_token.rs), so a raw token is never a
    /// needle and never persistable.
    pub async fn secret_values(repository: &Repository) -> laravel::Result<Vec<String>> {
        let mut values = Vec::new();

        for environment in Environment::query()
            .filter(Environment::repository_id.eq(repository.id))
            .get()
            .await?
        {
            values.extend(environment.secrets());
        }

        let build_ids: Vec<u64> = Build::query()
            .filter(Build::repository_id.eq(repository.id))
            .pluck(Build::id)
            .await?;

        if !build_ids.is_empty() {
            for output in BuildOutput::query()
                .filter(BuildOutput::build_id.is_in(build_ids))
                .get()
                .await?
            {
                if Environment::looks_secret(&output.name) {
                    values.push(output.value);
                }
            }
        }

        for mirror in Mirror::query()
            .filter(Mirror::repository_id.eq(repository.id))
            .get()
            .await?
        {
            let token: &str = mirror.token.as_ref();

            values.push(token.to_owned());
        }

        let mut user_ids = vec![repository.user_id];

        user_ids.extend(
            repository
                .members()
                .get()
                .await?
                .into_iter()
                .map(|membership| membership.user_id),
        );

        for user in User::query().filter(User::id.is_in(user_ids)).get().await? {
            if let Some(key) = &user.llm_api_key {
                let key: &str = key.as_ref();

                values.push(key.to_owned());
            }
        }

        if let Some(llm) = laravel::config::config().get::<crate::config::llm::Llm>()
            && let Some(instance_key) = &llm.anthropic_key
        {
            values.push(instance_key.clone());
        }

        Ok(values)
    }

    /// The redactor for one repository: every secret value any execution
    /// context of the repository can hold.
    pub async fn for_repository(repository: &Repository) -> laravel::Result<Redactor> {
        Ok(Redactor::new(Self::secret_values(repository).await?))
    }

    /// The redactor over several repositories at once — the search box spans
    /// every repository the viewer can read.
    pub async fn for_repositories(repositories: &[Repository]) -> laravel::Result<Redactor> {
        let mut values = Vec::new();

        for repository in repositories {
            values.extend(Self::secret_values(repository).await?);
        }

        Ok(Redactor::new(values))
    }
}
