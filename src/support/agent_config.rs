use laravel::config::config;
use serde::{Deserialize, Serialize};

/// The internal tools an agent can be given. The settings page manages which
/// of these are enabled; MCP servers add external tools on top.
pub const INTERNAL_TOOLS: [&str; 4] = ["list_files", "read_file", "run_command", "file_issue"];

fn default_tools() -> Vec<String> {
    INTERNAL_TOOLS.iter().map(|tool| tool.to_string()).collect()
}

fn enabled_by_default() -> bool {
    true
}

/// What an agent is allowed to do: the enabled internal tools plus the
/// external MCP servers it may call. Stored per user as JSON; absent means
/// the defaults (all internal tools, no MCP servers).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentConfig {
    #[serde(default = "default_tools")]
    pub tools: Vec<String>,
    #[serde(default)]
    pub mcp_servers: Vec<McpServer>,
    #[serde(default)]
    pub skills: Vec<AgentSkill>,
    #[serde(default)]
    pub plugins: Vec<AgentPlugin>,
}

impl AgentConfig {
    pub fn for_user(config: Option<&laravel::db::Json<AgentConfig>>) -> AgentConfig {
        config.map(|config| config.0.clone()).unwrap_or_default()
    }

    /// One MCP server per line, as `name url`; blank lines and `#` comments
    /// are ignored.
    pub fn parse_mcp_servers(text: &str) -> laravel::Result<Vec<McpServer>> {
        let mut servers = Vec::new();

        for line in text.lines() {
            let line = line.trim();

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let mut parts = line.split_whitespace();

            let (Some(name), Some(url)) = (parts.next(), parts.next()) else {
                laravel::abort!(422, "each MCP server line must be `name url`, got: {line}");
            };

            if !url.starts_with("http://") && !url.starts_with("https://") {
                laravel::abort!(422, "the MCP server {name} needs an http(s) url, got: {url}");
            }

            servers.push(McpServer {
                name: name.to_owned(),
                url: url.to_owned(),
                enabled: true,
                auth: None,
            });
        }

        Ok(servers)
    }

    pub fn mcp_servers_text(&self) -> String {
        self.mcp_servers
            .iter()
            .map(|server| format!("{} {}", server.name, server.url))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The names of the MCP servers that have auth stored, so the settings
    /// page can say "auth set" without ever sending the values.
    pub fn mcp_servers_with_auth(&self) -> Vec<String> {
        self.mcp_servers
            .iter()
            .filter(|server| server.auth.as_ref().is_some_and(|auth| !auth.is_empty()))
            .map(|server| server.name.clone())
            .collect()
    }

    /// Applies one `name bearer|header|clear` auth line to the matching
    /// configured server, encrypting the secret values at rest. Plain
    /// `name url` lines stay valid: a server without auth lines keeps no auth.
    pub fn apply_mcp_auth_line(servers: &mut [McpServer], line: &str) -> laravel::Result<()> {
        let usage = format!(
            "each MCP auth line must be `name bearer TOKEN`, `name header HEADER VALUE`, or `name clear`, got: {line}"
        );

        let Some((name, after_name)) = line.split_once(char::is_whitespace) else {
            laravel::abort!(422, "{usage}");
        };

        let after_name = after_name.trim_start();

        let (kind, rest) = match after_name.split_once(char::is_whitespace) {
            Some((kind, rest)) => (kind, rest.trim_start()),
            None => (after_name, ""),
        };

        let Some(server) = servers.iter_mut().find(|server| server.name == name) else {
            laravel::abort!(
                422,
                "the MCP auth line names '{name}', which is not a configured MCP server"
            );
        };

        match kind {
            "bearer" => {
                if rest.is_empty() {
                    laravel::abort!(422, "the MCP auth line for {name} needs a bearer token");
                }

                let auth = server.auth.get_or_insert_with(McpAuth::default);

                auth.bearer_token = Some(laravel::crypt::encrypt_string(rest)?);
            }
            "header" => {
                let Some((header_name, value)) = rest.split_once(char::is_whitespace) else {
                    laravel::abort!(
                        422,
                        "the MCP auth line for {name} needs `header HEADER VALUE`, got: {line}"
                    );
                };

                let value = value.trim_start();

                if value.is_empty() {
                    laravel::abort!(422, "the MCP auth line for {name} needs a header value");
                }

                let auth = server.auth.get_or_insert_with(McpAuth::default);

                let encrypted = laravel::crypt::encrypt_string(value)?;

                match auth.headers.iter_mut().find(|header| header.name == header_name) {
                    Some(existing) => existing.value = encrypted,
                    None => auth.headers.push(McpHeader {
                        name: header_name.to_owned(),
                        value: encrypted,
                    }),
                }
            }
            "clear" => server.auth = None,
            _ => laravel::abort!(422, "{usage}"),
        }

        Ok(())
    }

    /// Parses the MCP auth textarea, one line per instruction; blank lines and
    /// `#` comments are ignored. Each line applies to the named server.
    pub fn parse_mcp_auth(text: &str, servers: &mut [McpServer]) -> laravel::Result<()> {
        for line in text.lines() {
            let line = line.trim();

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            Self::apply_mcp_auth_line(servers, line)?;
        }

        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct McpServer {
    pub name: String,
    pub url: String,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    /// Per-server auth for the calls kiln makes. The values are encrypted at
    /// rest and never sent to the browser.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<McpAuth>,
}

/// The auth kiln sends with calls to one MCP server. Only ciphertext is ever
/// stored; the plaintext exists transiently while a request is built.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct McpAuth {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bearer_token: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<McpHeader>,
}

impl McpAuth {
    pub fn is_empty(&self) -> bool {
        self.bearer_token.is_none() && self.headers.is_empty()
    }

    /// The decrypted bearer token, if one is stored.
    pub fn bearer_token(&self) -> laravel::Result<Option<String>> {
        self.bearer_token
            .as_deref()
            .map(laravel::crypt::decrypt_string)
            .transpose()
    }

    /// The decrypted custom headers, if any are stored.
    pub fn headers(&self) -> laravel::Result<Vec<(String, String)>> {
        self.headers
            .iter()
            .map(|header| laravel::crypt::decrypt_string(&header.value).map(|value| (header.name.clone(), value)))
            .collect()
    }
}

/// One custom header of an MCP server's auth; the value is encrypted at rest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct McpHeader {
    pub name: String,
    pub value: String,
}

/// An installed agent skill: a directory with a `SKILL.md` (plus supporting
/// files), cloned or copied from `source` into kiln's storage. Enabled skills
/// are injected into the agent's context on dispatch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentSkill {
    pub name: String,
    pub source: String,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
}

impl AgentSkill {
    pub fn dir(&self, user_id: u64) -> String {
        config()
            .app
            .storage_path(format!("agent-skills/{user_id}/{}", self.name))
            .display()
            .to_string()
    }

    /// The skill's instructions, read from its `SKILL.md`.
    pub async fn instructions(&self, user_id: u64) -> laravel::Result<String> {
        let path = format!("{}/SKILL.md", self.dir(user_id));

        let contents = tokio::fs::read_to_string(&path)
            .await
            .map_err(|error| laravel::Error::msg(format!("couldn't read the skill {}: {error}", self.name)))?;

        // Skills are context, not code: keep them bounded.
        Ok(contents.chars().take(8_000).collect())
    }
}

/// The `kiln.agent-plugin.json` manifest of an agent plugin package.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    /// Instructions file (markdown) injected into the agent's context.
    #[serde(default)]
    pub instructions: Option<String>,
    /// MCP servers the plugin brings along; their tools join the agent's.
    #[serde(default)]
    pub mcp_servers: Vec<McpServer>,
}

/// An installed agent plugin: a versioned package cloned or copied from `source`
/// into kiln's storage. Enabled plugins shape every agent the user dispatches.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentPlugin {
    pub name: String,
    pub version: String,
    pub source: String,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
}

impl AgentPlugin {
    pub fn dir(&self, user_id: u64) -> String {
        config()
            .app
            .storage_path(format!("agent-plugins/{user_id}/{}", self.name))
            .display()
            .to_string()
    }

    /// The plugin's manifest, read from its `kiln.agent-plugin.json`.
    pub async fn manifest(&self, user_id: u64) -> laravel::Result<PluginManifest> {
        let path = format!("{}/kiln.agent-plugin.json", self.dir(user_id));

        let contents = tokio::fs::read_to_string(&path)
            .await
            .map_err(|error| laravel::Error::msg(format!("couldn't read the plugin {}: {error}", self.name)))?;

        serde_json::from_str(&contents)
            .map_err(|error| laravel::Error::msg(format!("bad kiln.agent-plugin.json in {}: {error}", self.name)))
    }

    /// The plugin's instructions, if it declares any.
    pub async fn instructions(&self, user_id: u64) -> laravel::Result<Option<String>> {
        let manifest = self.manifest(user_id).await?;

        let Some(file) = manifest.instructions else {
            return Ok(None);
        };

        let path = format!("{}/{file}", self.dir(user_id));

        let contents = tokio::fs::read_to_string(&path).await.map_err(|error| {
            laravel::Error::msg(format!(
                "couldn't read the plugin {}'s instructions: {error}",
                self.name
            ))
        })?;

        Ok(Some(contents.chars().take(8_000).collect()))
    }
}
