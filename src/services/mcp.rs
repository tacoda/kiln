use laravel::http::client;
use serde_json::{Value, json};

use crate::support::McpServer;

/// One tool an external MCP server offers.
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

/// Lists the tools an MCP server exposes, over streamable HTTP.
pub async fn list_tools(server: &McpServer) -> laravel::Result<Vec<McpTool>> {
    let session = initialize(server).await?;

    let response = rpc(server, "tools/list", json!({}), session.as_deref()).await?;

    let tools = response["result"]["tools"].as_array().cloned().unwrap_or_default();

    Ok(tools
        .iter()
        .map(|tool| McpTool {
            name: tool["name"].as_str().unwrap_or_default().to_owned(),
            description: tool["description"].as_str().unwrap_or_default().to_owned(),
            input_schema: tool["inputSchema"].clone(),
        })
        .filter(|tool| !tool.name.is_empty())
        .collect())
}

/// Calls one tool on an MCP server and returns its text content.
pub async fn call_tool(server: &McpServer, name: &str, input: &Value) -> laravel::Result<String> {
    let session = initialize(server).await?;

    let response = rpc(
        server,
        "tools/call",
        json!({ "name": name, "arguments": input }),
        session.as_deref(),
    )
    .await?;

    let content = response["result"]["content"].as_array().cloned().unwrap_or_default();

    let text = content
        .iter()
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n");

    if response["result"]["isError"].as_bool().unwrap_or(false) {
        laravel::abort!(
            502,
            "the MCP server {} reported an error calling {name}: {text}",
            server.name
        );
    }

    Ok(text)
}

/// The MCP handshake; returns the session id the server assigned, if any.
async fn initialize(server: &McpServer) -> laravel::Result<Option<String>> {
    let (response, session) = rpc_full(
        server,
        "initialize",
        json!({
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "kiln", "version": "0.1.0" },
        }),
        None,
    )
    .await?;

    let session = session.or_else(|| response["result"]["sessionId"].as_str().map(str::to_owned));

    if let Some(session_id) = &session {
        rpc(server, "notifications/initialized", json!({}), Some(session_id)).await?;
    }

    Ok(session)
}

async fn rpc(server: &McpServer, method: &str, params: Value, session: Option<&str>) -> laravel::Result<Value> {
    Ok(rpc_full(server, method, params, session).await?.0)
}

async fn rpc_full(
    server: &McpServer,
    method: &str,
    params: Value,
    session: Option<&str>,
) -> laravel::Result<(Value, Option<String>)> {
    let mut request = client::post(&server.url)
        .header("accept", "application/json, text/event-stream")
        .header("content-type", "application/json")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params,
        }));

    if let Some(session_id) = session {
        request = request.header("mcp-session-id", session_id);
    }

    // The server's configured auth goes on every call; decryption failures
    // name the server, never the stored secret.
    if let Some(auth) = &server.auth {
        let bearer = auth.bearer_token().map_err(|error| {
            laravel::Error::msg(format!(
                "couldn't decrypt the auth of the MCP server {}: {error}",
                server.name
            ))
        })?;

        if let Some(token) = bearer {
            request = request.header("authorization", format!("Bearer {token}"));
        }

        for (name, value) in auth.headers().map_err(|error| {
            laravel::Error::msg(format!(
                "couldn't decrypt the auth of the MCP server {}: {error}",
                server.name
            ))
        })? {
            request = request.header(&name, &value);
        }
    }

    let response = request.ensure_successful().await?;

    let session_id = response
        .headers()
        .get("mcp-session-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);

    let body = response.text();

    // Streamable HTTP answers with either plain JSON or an SSE stream whose
    // `data:` lines carry the JSON-RPC responses.
    let payload: String = if body.trim_start().starts_with("data:") {
        body.lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("{}")
            .to_owned()
    } else {
        body.into_owned()
    };

    let message: Value = serde_json::from_str(&payload)
        .map_err(|error| laravel::Error::msg(format!("bad JSON-RPC response from {}: {error}", server.url)))?;

    if let Some(error) = message.get("error") {
        laravel::abort!(502, "the MCP server {} failed {method}: {error}", server.name);
    }

    Ok((message, session_id))
}
