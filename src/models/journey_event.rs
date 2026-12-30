use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{AgentRun, Build, ChangeRequest, Issue, Repository, User};

/// One entry in a repository's history: an append-only record of what
/// happened — changes, runs, issues, agents, reviews, deploys, admin.
#[model]
pub struct JourneyEvent {
    pub id: u64,
    pub repository_id: u64,
    pub change_request_id: Option<u64>,
    pub build_id: Option<u64>,
    pub agent_run_id: Option<u64>,
    pub issue_id: Option<u64>,
    pub user_id: Option<u64>,
    pub kind: String,
    pub summary: String,
    pub created_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to(foreign_key = "change_request_id")]
    pub change_request: BelongsTo<Option<ChangeRequest>>,
    #[belongs_to(foreign_key = "build_id")]
    pub build: BelongsTo<Option<Build>>,
    #[belongs_to(foreign_key = "agent_run_id")]
    pub agent_run: BelongsTo<Option<AgentRun>>,
    #[belongs_to(foreign_key = "issue_id")]
    pub issue: BelongsTo<Option<Issue>>,
    #[belongs_to(foreign_key = "user_id")]
    pub actor: BelongsTo<Option<User>>,
}

/// The kind groups the History tab filters by, each with the kind prefixes
/// that belong to it. One table drives the filter and the row badges.
pub const KIND_GROUPS: &[(&str, &str, &[&str])] = &[
    ("changes", "Changes", &["change_request.", "branch.", "discussion."]),
    ("runs", "Runs", &["firing.", "console."]),
    ("issues", "Issues", &["issue."]),
    ("agents", "Agents", &["agent.", "change_request.agent_filed"]),
    (
        "reviews",
        "Reviews",
        &[
            "change_request.approved",
            "change_request.changes_requested",
            "change_request.review_requested",
            "change_request.review_withdrawn",
        ],
    ),
    ("deploys", "Deploys", &["deploy.", "deployment."]),
    (
        "admin",
        "Admin",
        &[
            "repository.",
            "member.",
            "mirror.",
            "environment.",
            "workflow.",
            "settings.",
        ],
    ),
];

impl JourneyEvent {
    /// Where a notification about this event opens: the exact item the
    /// event concerns, when it has one.
    pub fn target_url(&self) -> Option<String> {
        if let Some(id) = self.change_request_id {
            Some(format!("/change-requests/{id}"))
        } else if let Some(id) = self.build_id {
            Some(format!("/builds/{id}"))
        } else if let Some(id) = self.agent_run_id {
            Some(format!("/agent-runs/{id}"))
        } else if let Some(id) = self.issue_id {
            Some(format!("/issues/{id}"))
        } else {
            None
        }
    }

    /// The link every notification carries: the target item, or the
    /// repository history the event is logged in when there is no item.
    pub fn link(&self) -> String {
        self.target_url()
            .unwrap_or_else(|| format!("/repositories/{}/history", self.repository_id))
    }

    /// The filter group a kind belongs to; unknown kinds count as admin.
    pub fn group_of(kind: &str) -> &'static str {
        KIND_GROUPS
            .iter()
            .find(|(_, _, prefixes)| prefixes.iter().any(|prefix| kind.starts_with(prefix)))
            .map(|(group, _, _)| *group)
            .unwrap_or("admin")
    }
}

#[factory(JourneyEvent)]
pub struct JourneyEventFactory;

impl JourneyEventFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<JourneyEvent> {
        create!(JourneyEvent {
            repository_id: 1,
            kind: "note".to_owned(),
            summary: "something happened".to_owned(),
        })
    }
}
