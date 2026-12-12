use laravel::config::Section;

/// Credentials for the LLM provider an agent dispatches to, resolved in
/// order: the dispatching user's connection, then the environment.
#[derive(Debug, Clone, Section)]
pub struct Llm {
    #[env("ANTHROPIC_API_KEY")]
    pub anthropic_key: Option<String>,
    #[env("ANTHROPIC_MODEL", default = "claude-sonnet-4-5")]
    pub anthropic_model: String,
    /// The API root; an Anthropic-compatible proxy can replace it.
    #[env("ANTHROPIC_BASE_URL", default = "https://api.anthropic.com")]
    pub base_url: String,
}
