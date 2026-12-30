use serde::{Deserialize, Serialize};

/// The notification categories a user can tune in Settings/account. Each
/// category maps to the journey event kinds it covers; `of_kind` is the one
/// place that mapping lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationCategory {
    /// Comments on changes and issues, review requests and decisions.
    CommentsReviews,
    /// Firing starts, passes, failures, cancellations, console output.
    RunResults,
    /// Deploy and person gates waiting on a decision, deploy outcomes.
    ApprovalsDeploys,
    /// Agent sessions finishing or failing, duty agents filing work.
    AgentSessions,
    /// Repository settings, members, mirrors, environments, workflows.
    RepositoryAdmin,
}

impl NotificationCategory {
    pub const ALL: [NotificationCategory; 5] = [
        NotificationCategory::CommentsReviews,
        NotificationCategory::RunResults,
        NotificationCategory::ApprovalsDeploys,
        NotificationCategory::AgentSessions,
        NotificationCategory::RepositoryAdmin,
    ];

    /// The JSON key and form field name for the category.
    pub fn key(self) -> &'static str {
        match self {
            NotificationCategory::CommentsReviews => "comments_reviews",
            NotificationCategory::RunResults => "run_results",
            NotificationCategory::ApprovalsDeploys => "approvals_deploys",
            NotificationCategory::AgentSessions => "agent_sessions",
            NotificationCategory::RepositoryAdmin => "repository_admin",
        }
    }

    /// The human label for the Settings form.
    pub fn label(self) -> &'static str {
        match self {
            NotificationCategory::CommentsReviews => "Comments & reviews",
            NotificationCategory::RunResults => "Run results",
            NotificationCategory::ApprovalsDeploys => "Waiting approvals & deploys",
            NotificationCategory::AgentSessions => "Agent sessions",
            NotificationCategory::RepositoryAdmin => "Repository & admin changes",
        }
    }

    /// The category a journey event kind belongs to. This is the single
    /// mapping from event kind to notification category.
    pub fn of_kind(kind: &str) -> NotificationCategory {
        if kind.starts_with("firing.") || kind.starts_with("console.") {
            NotificationCategory::RunResults
        } else if kind.starts_with("deploy.") || kind.starts_with("deployment.") {
            NotificationCategory::ApprovalsDeploys
        } else if kind.starts_with("agent.") || kind == "change_request.agent_filed" {
            NotificationCategory::AgentSessions
        } else if kind.starts_with("issue.")
            || kind.starts_with("discussion.")
            || kind.starts_with("change_request.")
        {
            NotificationCategory::CommentsReviews
        } else {
            // repository.*, member.*, mirror.*, environment.*, workflow.*,
            // settings.*, sample.*, branch.* and anything unknown.
            NotificationCategory::RepositoryAdmin
        }
    }
}

fn default_on() -> bool {
    true
}

/// Which categories this user wants notified about. Every category defaults
/// on — actionable items always arrive unless the user turns them off — and
/// missing keys in a stored document also read as on.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NotificationPreferences {
    #[serde(default = "default_on")]
    pub comments_reviews: bool,
    #[serde(default = "default_on")]
    pub run_results: bool,
    #[serde(default = "default_on")]
    pub approvals_deploys: bool,
    #[serde(default = "default_on")]
    pub agent_sessions: bool,
    #[serde(default = "default_on")]
    pub repository_admin: bool,
}

impl Default for NotificationPreferences {
    fn default() -> Self {
        Self {
            comments_reviews: true,
            run_results: true,
            approvals_deploys: true,
            agent_sessions: true,
            repository_admin: true,
        }
    }
}

impl NotificationPreferences {
    pub fn allows(&self, category: NotificationCategory) -> bool {
        match category {
            NotificationCategory::CommentsReviews => self.comments_reviews,
            NotificationCategory::RunResults => self.run_results,
            NotificationCategory::ApprovalsDeploys => self.approvals_deploys,
            NotificationCategory::AgentSessions => self.agent_sessions,
            NotificationCategory::RepositoryAdmin => self.repository_admin,
        }
    }

    pub fn get(&self, category: NotificationCategory) -> bool {
        self.allows(category)
    }

    pub fn set(&mut self, category: NotificationCategory, on: bool) {
        match category {
            NotificationCategory::CommentsReviews => self.comments_reviews = on,
            NotificationCategory::RunResults => self.run_results = on,
            NotificationCategory::ApprovalsDeploys => self.approvals_deploys = on,
            NotificationCategory::AgentSessions => self.agent_sessions = on,
            NotificationCategory::RepositoryAdmin => self.repository_admin = on,
        }
    }
}
