use laravel::config::Section;
use laravel::http::client;
use serde_json::{Value, json};

use crate::config::llm::Llm;
use crate::models::{Repository, User};

/// The credential set an agent dispatch resolves to.
#[derive(Clone)]
pub struct Credentials {
    pub api_key: String,
    pub model: String,
    pub base_url: String,
}

/// Resolves the credential in order: the dispatching user's connection, then
/// the environment. Returns `None` when nothing is connected.
pub fn resolve(user: &User, llm: Section<Llm>) -> Option<Credentials> {
    let base_url = user
        .llm_base_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .unwrap_or(&llm.base_url)
        .trim_end_matches('/')
        .to_owned();

    if let Some(key) = &user.llm_api_key {
        return Some(Credentials {
            api_key: key.to_string(),
            model: user.llm_model.clone().unwrap_or_else(|| llm.anthropic_model.clone()),
            base_url,
        });
    }

    llm.anthropic_key.clone().map(|api_key| Credentials {
        api_key,
        model: llm.anthropic_model.clone(),
        base_url,
    })
}

/// Resolves the credential for an agent run on a repository: the repository's
/// own provider when one is connected, else the given user's connection, then
/// the environment. Workflow agent steps pass the repository owner as the
/// fallback user; a manually dispatched agent passes the dispatcher.
pub fn resolve_for_repository(repository: &Repository, user: &User, llm: Section<Llm>) -> Option<Credentials> {
    if let Some(key) = &repository.llm_api_key {
        let base_url = repository
            .llm_base_url
            .as_deref()
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .unwrap_or(&llm.base_url)
            .trim_end_matches('/')
            .to_owned();

        return Some(Credentials {
            api_key: key.to_string(),
            model: repository
                .llm_model
                .clone()
                .filter(|model| !model.trim().is_empty())
                .unwrap_or_else(|| llm.anthropic_model.clone()),
            base_url,
        });
    }

    resolve(user, llm)
}

/// Keeps a stored key out of an error message: the API key never appears in
/// logs, session errors, or tool results.
pub fn redact(text: &str, api_key: &str) -> String {
    if api_key.is_empty() {
        text.to_owned()
    } else {
        text.replace(api_key, "[redacted]")
    }
}

/// Verifies a connection with one small safe request: it checks the base URL,
/// the key and the model, and stores nothing. The failure message never
/// carries the key.
pub async fn test_connection(credentials: &Credentials) -> laravel::Result<()> {
    let result: laravel::Result<()> = async {
        let response = client::post(format!("{}/v1/messages", credentials.base_url))
            .header("x-api-key", &credentials.api_key)
            .header("anthropic-version", "2023-06-01")
            .json(json!({
                "model": credentials.model,
                "max_tokens": 1,
                "messages": [{ "role": "user", "content": "ping" }],
            }))
            .send()
            .await?;

        if !response.status().is_success() {
            laravel::abort!(502, "the provider answered HTTP {}", response.status());
        }

        Ok(())
    }
    .await;

    result.map_err(|error: laravel::Error| laravel::Error::msg(redact(&error.to_string(), &credentials.api_key)))
}

/// The tokens one Anthropic response spent.
#[derive(Clone, Copy, Debug, Default)]
pub struct Usage {
    pub input: i64,
    pub output: i64,
}

/// Sends one Anthropic messages request and returns the response's content
/// blocks plus its stop reason and the tokens it spent.
pub async fn messages(
    credentials: &Credentials,
    system: &str,
    messages: &[Value],
    tools: &Value,
) -> laravel::Result<(Vec<Value>, String, Usage)> {
    let response = client::post(format!("{}/v1/messages", credentials.base_url))
        .header("x-api-key", &credentials.api_key)
        .header("anthropic-version", "2023-06-01")
        .json(json!({
            "model": credentials.model,
            "max_tokens": 4096,
            "system": system,
            "messages": messages,
            "tools": tools,
        }))
        .ensure_successful()
        .await?;

    let body: Value = response.json()?;

    let blocks = body["content"].as_array().cloned().unwrap_or_default();

    let stop = body["stop_reason"].as_str().unwrap_or("error").to_owned();

    let usage = Usage {
        input: body["usage"]["input_tokens"].as_i64().unwrap_or(0),
        output: body["usage"]["output_tokens"].as_i64().unwrap_or(0),
    };

    Ok((blocks, stop, usage))
}

/// Pulls the JSON out of a `tool_use` block's input.
pub fn tool_input(block: &Value) -> Value {
    block["input"].clone()
}

/// The text of a `text` block, if this block is one.
pub fn block_text(block: &Value) -> Option<String> {
    block["text"].as_str().map(str::to_owned)
}

/// The tool call of a `tool_use` block, if this block is one: its id, name,
/// and input.
pub fn block_tool_use(block: &Value) -> Option<(String, String, Value)> {
    let id = block["id"].as_str()?.to_owned();
    let name = block["name"].as_str()?.to_owned();

    Some((id, name, tool_input(block)))
}
