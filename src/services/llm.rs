use laravel::config::Section;
use laravel::http::client;
use serde_json::{Value, json};

use crate::config::llm::Llm;
use crate::models::User;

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
