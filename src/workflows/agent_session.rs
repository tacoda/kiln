use laravel::broadcast;
use laravel::config::Section;
use laravel::model::{create, update};
use laravel::process::Process;
use laravel::queue::Queueable;
use laravel::task;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::llm::Llm;
use crate::events::AgentSessionAppended;
use crate::models::{AgentRun, AgentSessionLine, AgentStatus, Issue, IssueComment, User};
use crate::services::{self, llm};
use crate::support::{AgentConfig, Redactor};

const MAX_EXCHANGES: usize = 12;
const TOOL_OUTPUT_LIMIT: usize = 4_000;

/// The message carried by the error a cancelled agent loop raises. The loop
/// checks for a cancellation between LLM turns and tool calls, so a cancel
/// request is noticed without waiting for the current call to finish.
const CANCELLED_MESSAGE: &str = "the agent session was cancelled";

fn cancellation() -> laravel::Error {
    laravel::Error::msg(CANCELLED_MESSAGE)
}

fn is_cancellation(error: &laravel::Error) -> bool {
    error.to_string().contains(CANCELLED_MESSAGE)
}

/// What a session did with its leftover work when it ended: nothing to file,
/// a clean worktree that leaves no change request, or a change request filed
/// from the work. Recorded as the workflow step's output.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum FileOutcome {
    NotFiling,
    NoChanges,
    Filed { change_request_id: u64, number: i64 },
}

/// Runs one agent session: a tool-use loop against the LLM provider, with
/// every exchange recorded on the run's session and streamed live.
#[derive(Queueable)]
pub struct AgentSession {
    pub agent_run_id: u64,
}

#[workflow(name = "agents.session")]
impl AgentSession {
    async fn handle(self, run: &Run, llm: Section<Llm>) -> laravel::Result<()> {
        run.step("agent session", self.converse(llm, None)).await?;

        // A filing agent's leftovers become a change: the worktree's
        // changes commit and the checks fire, so the request can land the
        // way any change does.
        run.step("file the work", self.file_the_work()).await?;

        run.step("finish", self.finish(AgentStatus::Succeeded)).await?;

        Ok(())
    }

    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        // A cancelled session keeps its cancelled terminal status.
        if agent_run.status == AgentStatus::Cancelled {
            AgentSessionAppended {
                agent_run_id: agent_run.id,
            }
            .dispatch()
            .await?;

            return Ok(());
        }

        // The stored failure message is masked like every other text surface.
        let repository = agent_run.repository().first_or_fail().await?;
        let redactor = Redactor::for_repository(&repository).await?;

        let mut agent_run = agent_run;

        update!(agent_run {
            status: AgentStatus::Failed,
            result: Some(redactor.mask(&error.to_string())),
            finished_at: Some(laravel::now()),
        })
        .await?;

        AgentSessionAppended {
            agent_run_id: agent_run.id,
        }
        .dispatch()
        .await?;

        Ok(())
    }
}

impl AgentSession {
    /// Runs a session inline, for a workflow's agent step. The build waits for
    /// the terminal status instead of marking the step succeeded at dispatch.
    pub async fn execute(&self, llm: Section<Llm>, model: Option<&str>) -> laravel::Result<FileOutcome> {
        let result = async {
            self.converse(llm, model).await?;
            let outcome = self.file_the_work().await?;
            self.finish(AgentStatus::Succeeded).await?;

            Ok(outcome)
        }
        .await;

        if let Err(error) = &result {
            // A cancelled session keeps its cancelled terminal status; the
            // failure hook must not overwrite it with a failure.
            let agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

            if agent_run.status != AgentStatus::Cancelled {
                let _ = AgentSession {
                    agent_run_id: self.agent_run_id,
                }
                .failed(error)
                .await;
            }
        }

        result
    }

    async fn converse(&self, llm: Section<Llm>, model: Option<&str>) -> laravel::Result<()> {
        let mut agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        // A retry after a cancel request finds the terminal status already
        // recorded and stops without talking to the provider again.
        if agent_run.status == AgentStatus::Cancelled {
            return Ok(());
        }

        let owner = agent_run.user().first_or_fail().await?;
        let repository = agent_run.repository().first_or_fail().await?;

        // Every session line is masked before it is stored or broadcast, so a
        // secret echoed by a tool result or the answer never lands raw.
        let redactor = Redactor::for_repository(&repository).await?;

        update!(agent_run {
            status: AgentStatus::Running,
            started_at: Some(laravel::now()),
        })
        .await?;

        // The repository's own provider wins when one is connected; otherwise
        // the dispatching user's credential (then the environment) applies.
        let Some(credentials) = services::llm::resolve_for_repository(&repository, &owner, llm) else {
            return Err(crate::support::refused(
                "no LLM provider connected: add one on the settings page, in the repository settings, or set ANTHROPIC_API_KEY",
            )
            .into());
        };

        let model = model.map(str::to_owned).unwrap_or_else(|| credentials.model.clone());

        let credentials = services::llm::Credentials {
            model: model.clone(),
            ..credentials
        };

        update!(agent_run { model: model.clone() }).await?;

        let mut system = String::from(
            "You are a kiln agent: you inspect a build of a git repository \
            and answer the dispatcher's prompt. Use the tools to look around. \
            Be concise and concrete.",
        );

        // Enabled skills are installed instructions: each SKILL.md joins the
        // agent's context.
        let config = AgentConfig::for_user(owner.agent_config.as_ref());

        for skill in config.skills.iter().filter(|skill| skill.enabled) {
            match skill.instructions(owner.id).await {
                Ok(instructions) => {
                    system.push_str(&format!("\n\n# Skill: {}\n{instructions}", skill.name));
                }
                Err(error) => {
                    tracing::warn!(skill = %skill.name, %error, "couldn't load the skill's instructions");
                }
            }
        }

        // Enabled agent plugins contribute their instructions the same way.
        for plugin in config.plugins.iter().filter(|plugin| plugin.enabled) {
            match plugin.instructions(owner.id).await {
                Ok(Some(instructions)) => {
                    system.push_str(&format!("\n\n# Plugin: {}\n{instructions}", plugin.name));
                }
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(plugin = %plugin.name, %error, "couldn't load the plugin's instructions");
                }
            }
        }

        let mut messages = vec![json!({
            "role": "user",
            "content": format!(
                "{}\n\nThe working directory is {}.",
                agent_run.prompt,
                self.working_dir(&agent_run),
            ),
        })];

        let tools = self.tool_definitions(&owner).await?;

        let mut seq: i64 = 0;

        let mut tokens = services::llm::Usage::default();

        for _ in 0..MAX_EXCHANGES {
            // A cancel request stops the loop between LLM turns.
            if self.record_if_cancelled().await? {
                return Ok(());
            }

            // The stored key must never end up in the session record, so
            // provider errors are redacted before they are stored.
            let (blocks, stop, usage) = llm::messages(&credentials, &system, &messages, &tools)
                .await
                .map_err(|error| laravel::Error::msg(llm::redact(&error.to_string(), &credentials.api_key)))?;

            tokens.input += usage.input;
            tokens.output += usage.output;

            update!(agent_run {
                input_tokens: tokens.input,
                output_tokens: tokens.output,
            })
            .await?;

            messages.push(json!({ "role": "assistant", "content": blocks }));

            self.record(&mut seq, "assistant", &blocks, &redactor).await?;

            if stop == "end_turn" {
                let result = blocks.iter().filter_map(llm::block_text).collect::<Vec<_>>().join("\n");

                let mut agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

                update!(agent_run {
                    result: Some(redactor.mask(&result))
                })
                .await?;

                return Ok(());
            }

            let mut results = Vec::new();

            for block in &blocks {
                let Some((id, name, input)) = llm::block_tool_use(block) else {
                    continue;
                };

                // ...and between tool calls, so a long-running command is
                // the only thing a cancel waits on (it is terminated there).
                if self.record_if_cancelled().await? {
                    return Ok(());
                }

                let output = match self.execute_tool(&agent_run, &name, &input).await {
                    Ok(output) => output,
                    Err(error) if is_cancellation(&error) => {
                        self.record_if_cancelled().await?;

                        return Ok(());
                    }
                    Err(error) => return Err(error),
                };

                results.push(json!({
                    "type": "tool_result",
                    "tool_use_id": id,
                    "content": output,
                }));
            }

            if results.is_empty() {
                return Err(laravel::Error::msg("the agent answered without text or tool calls"));
            }

            messages.push(json!({ "role": "user", "content": results }));

            self.record(&mut seq, "tool", &results, &redactor).await?;
        }

        Err(laravel::Error::msg(
            "the agent hit its exchange limit without answering",
        ))
    }

    /// The tools this run may use: the dispatcher's enabled internal tools
    /// plus every tool of their enabled MCP servers, namespaced
    /// `mcp__{server}__{tool}`.
    async fn tool_definitions(&self, owner: &User) -> laravel::Result<Value> {
        let config = AgentConfig::for_user(owner.agent_config.as_ref());

        let mut tools = Vec::new();

        for name in &config.tools {
            if let Some(definition) = internal_tool(name) {
                tools.push(definition);
            }
        }

        // MCP servers come from the config and from enabled agent plugins.
        let mut mcp_servers = config.mcp_servers.clone();

        for plugin in config.plugins.iter().filter(|plugin| plugin.enabled) {
            match plugin.manifest(owner.id).await {
                Ok(manifest) => mcp_servers.extend(manifest.mcp_servers),
                Err(error) => {
                    tracing::warn!(plugin = %plugin.name, %error, "couldn't read the plugin's manifest");
                }
            }
        }

        for server in mcp_servers.iter().filter(|server| server.enabled) {
            match services::mcp::list_tools(server).await {
                Ok(mcp_tools) => {
                    for tool in mcp_tools {
                        tools.push(json!({
                            "name": format!("mcp__{}__{}", server.name, tool.name),
                            "description": format!("[{}] {}", server.name, tool.description),
                            "input_schema": tool.input_schema,
                        }));
                    }
                }
                Err(error) => {
                    tracing::warn!(server = %server.name, %error, "couldn't list the MCP server's tools");
                }
            }
        }

        Ok(Value::Array(tools))
    }

    async fn execute_tool(&self, agent_run: &AgentRun, name: &str, input: &Value) -> laravel::Result<String> {
        let dir = self.working_dir(agent_run);

        if let Some((server_name, tool_name)) = name.strip_prefix("mcp__").and_then(|rest| rest.split_once("__")) {
            return Ok(self.tool_call_mcp(agent_run, server_name, tool_name, input).await);
        }

        match name {
            "list_files" => Ok(self.tool_list_files(&dir).await),
            "read_file" => Ok(self
                .tool_read_file(&dir, input["path"].as_str().unwrap_or_default())
                .await),
            "run_command" => {
                self.tool_run_command(&dir, input["command"].as_str().unwrap_or_default())
                    .await
            }
            "file_issue" => Ok(self
                .tool_file_issue(
                    agent_run,
                    input["title"].as_str().unwrap_or_default(),
                    input["body"].as_str().unwrap_or_default(),
                )
                .await),
            _ => Ok(format!("unknown tool {name}")),
        }
    }

    async fn tool_call_mcp(&self, agent_run: &AgentRun, server_name: &str, tool_name: &str, input: &Value) -> String {
        let owner = match agent_run.user().first_or_fail().await {
            Ok(owner) => owner,
            Err(error) => return format!("couldn't load the dispatcher: {error}"),
        };

        let config = AgentConfig::for_user(owner.agent_config.as_ref());

        let mut servers = config.mcp_servers.clone();

        for plugin in config.plugins.iter().filter(|plugin| plugin.enabled) {
            if let Ok(manifest) = plugin.manifest(owner.id).await {
                servers.extend(manifest.mcp_servers);
            }
        }

        let Some(server) = servers
            .iter()
            .find(|server| server.name == server_name && server.enabled)
        else {
            return format!("the MCP server {server_name} is not configured or enabled");
        };

        match services::mcp::call_tool(server, tool_name, input).await {
            Ok(output) => output,
            Err(error) => {
                // A tool result is recorded on the session, so any configured
                // auth value the server echoed back is masked out.
                let mut message = format!("the MCP call failed: {error}");

                if let Some(auth) = &server.auth {
                    if let Ok(Some(token)) = auth.bearer_token() {
                        message = llm::redact(&message, &token);
                    }

                    if let Ok(headers) = auth.headers() {
                        for (_, value) in headers {
                            message = llm::redact(&message, &value);
                        }
                    }
                }

                message
            }
        }
    }

    async fn tool_list_files(&self, dir: &str) -> String {
        let mut entries = Vec::new();

        let mut stack = vec![dir.to_owned()];

        while let Some(current) = stack.pop() {
            let mut reader = match tokio::fs::read_dir(&current).await {
                Ok(reader) => reader,
                Err(_) => continue,
            };

            while let Ok(Some(entry)) = reader.next_entry().await {
                let path = entry.path().display().to_string();

                if entry.file_type().await.is_ok_and(|kind| kind.is_dir()) {
                    if entries.len() < 200 {
                        stack.push(path);
                    }
                } else {
                    entries.push(path.replace(&format!("{dir}/"), ""));
                }
            }
        }

        entries.join("\n")
    }

    async fn tool_read_file(&self, dir: &str, path: &str) -> String {
        if path.contains("..") {
            return "refused: the path escapes the build directory".to_owned();
        }

        match tokio::fs::read_to_string(format!("{dir}/{path}")).await {
            Ok(contents) => contents.chars().take(TOOL_OUTPUT_LIMIT).collect(),
            Err(error) => format!("could not read {path}: {error}"),
        }
    }

    /// Runs one shell command in the working directory. While it runs, the
    /// loop polls the run's status so a cancel request terminates the child
    /// process instead of waiting out the command.
    async fn tool_run_command(&self, dir: &str, command: &str) -> laravel::Result<String> {
        let process = crate::support::shell(command)
            .path(dir)
            .timeout(5.minutes())
            .idle_timeout(2.minutes())
            .start()?;

        loop {
            if !process.running() {
                break;
            }

            if self.cancel_requested().await? {
                // Terminates the child and its process group, then reports
                // the cancellation to the loop.
                let _ = process.stop(2.seconds()).await;

                return Err(cancellation());
            }

            task::sleep(250.milliseconds()).await;
        }

        let result = process.wait().await?;

        let mut output = result.output().to_string();

        if result.failed() {
            output.push_str(result.error_output().as_ref());
        }

        truncate(&mut output, TOOL_OUTPUT_LIMIT);

        Ok(output)
    }

    async fn tool_file_issue(&self, agent_run: &AgentRun, title: &str, body: &str) -> String {
        match async {
            let issue = create!(Issue {
                repository_id: agent_run.repository_id,
                user_id: agent_run.user_id,
                number: next_issue_number(agent_run.repository_id).await,
                title: title.to_owned(),
                body: Some(format!(
                    "{body}\n\n_Filed by an agent during build #{}._",
                    agent_run.build_id.unwrap_or(0)
                )),
                state: crate::models::IssueState::Open,
            })
            .await?;

            Ok::<_, laravel::Error>(format!("filed issue #{} at /issues/{}", issue.number, issue.id))
        }
        .await
        {
            Ok(summary) => summary,
            Err(error) => format!("couldn't file the issue: {error}"),
        }
    }

    /// A filing agent's leftovers land as a change — but only when there are
    /// leftovers. A duty agent works in a temporary branch/worktree; a clean
    /// worktree (or a cancelled or failed session) removes it and leaves no
    /// change request behind. When the session did change files, the work
    /// commits, the temporary branch becomes a change request's head, checks
    /// fire on it, and the history ties the run, the firing, and the request
    /// to each other.
    async fn file_the_work(&self) -> laravel::Result<FileOutcome> {
        let agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        if !agent_run.file {
            return Ok(FileOutcome::NotFiling);
        }

        // A cancelled duty agent leaves no change request: its temporary
        // branch and worktree are cleaned up.
        if agent_run.status == AgentStatus::Cancelled {
            self.cleanup_duty().await?;

            return Ok(FileOutcome::NotFiling);
        }

        let Some(change_request_id) = agent_run.change_request_id else {
            return self.file_duty_work(&agent_run).await;
        };

        let change_request = crate::models::ChangeRequest::find_or_fail(change_request_id).await?;

        let changed = crate::support::worktree_status(&change_request).await?;

        if changed.is_empty() {
            return Ok(FileOutcome::NoChanges);
        }

        let message = format!("agent: {}", agent_run.prompt.chars().take(60).collect::<String>());

        let sha = crate::support::commit_worktree_as(
            &change_request,
            &message,
            crate::support::AGENT_COMMIT_NAME,
            crate::support::AGENT_COMMIT_EMAIL,
        )
        .await?;

        let build_id = crate::support::fire_change_checks(&change_request).await?;

        let repository = change_request.repository().first_or_fail().await?;

        let actor = agent_run.user().first_or_fail().await?;

        crate::actions::record_journey(
            &repository,
            "change_request.agent_filed",
            &format!(
                "the agent filed its work as {} — checks firing as firing #{}",
                &sha[..7.min(sha.len())],
                build_id
            ),
            Some(&change_request),
            Some(&crate::models::Build::find_or_fail(build_id).await?),
            Some(&agent_run),
            Some(&actor),
        )
        .await?;

        Ok(FileOutcome::Filed {
            change_request_id: change_request.id,
            number: change_request.number,
        })
    }

    /// The duty path of `file_the_work`: no change request exists yet, so the
    /// session's worktree decides — clean means no request (and the temporary
    /// branch/worktree are removed), changed means the branch converts into a
    /// change request's head and the work files on it.
    async fn file_duty_work(&self, agent_run: &AgentRun) -> laravel::Result<FileOutcome> {
        let repository = agent_run.repository().first_or_fail().await?;
        let owner = agent_run.user().first_or_fail().await?;

        let branch = crate::support::duty_branch(agent_run.id);
        let dir = crate::support::duty_worktree_dir(agent_run.id);

        let changed = dir_status(&dir).await?;

        if changed.is_empty() {
            self.cleanup_duty().await?;

            let build = agent_run.build().first().await?;

            crate::actions::record_journey(
                &repository,
                "agent.finished",
                &format!("agent run #{} left no changes — no change request opened", agent_run.id),
                None,
                build.as_ref(),
                Some(agent_run),
                Some(&owner),
            )
            .await?;

            return Ok(FileOutcome::NoChanges);
        }

        // The session's work commits as the agent first, so the branch can
        // be handed to a change request with the work already on it.
        let message = format!("agent: {}", agent_run.prompt.chars().take(60).collect::<String>());

        let sha = commit_dir_as(
            &dir,
            &message,
            crate::support::AGENT_COMMIT_NAME,
            crate::support::AGENT_COMMIT_EMAIL,
        )
        .await?;

        // The duty worktree comes off the branch before the request's own
        // worktree attaches to it.
        crate::support::remove_duty_worktree(repository.id, agent_run.id).await?;

        let title = format!("duty: {}", agent_run.prompt.chars().take(60).collect::<String>());

        let change_request = crate::actions::open_change_request_with_branches(
            &repository,
            &owner,
            &title,
            &Some(agent_run.prompt.clone()),
            None,
            None,
            Some(&branch),
        )
        .await?;

        let mut agent_run = AgentRun::find_or_fail(agent_run.id).await?;

        update!(agent_run {
            change_request_id: Some(change_request.id),
        })
        .await?;

        let build_id = crate::support::fire_change_checks(&change_request).await?;

        let build = crate::models::Build::find_or_fail(build_id).await?;

        crate::actions::record_journey(
            &repository,
            "change_request.agent_filed",
            &format!(
                "the agent filed its work as {} — checks firing as firing #{}",
                &sha[..7.min(sha.len())],
                build_id
            ),
            Some(&change_request),
            Some(&build),
            Some(&agent_run),
            Some(&owner),
        )
        .await?;

        Ok(FileOutcome::Filed {
            change_request_id: change_request.id,
            number: change_request.number,
        })
    }

    /// Removes a duty agent's temporary worktree and branch, so a session that
    /// filed nothing (or was cancelled) leaves nothing behind.
    pub async fn cleanup_duty(&self) -> laravel::Result<()> {
        let agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        let repository_id = agent_run.repository_id;
        let branch = crate::support::duty_branch(agent_run.id);

        crate::support::remove_duty_worktree(repository_id, agent_run.id).await?;

        if crate::support::branch_exists(repository_id, &branch).await? {
            let _ = crate::support::delete_branch(repository_id, &branch).await;
        }

        Ok(())
    }

    /// Whether a cancel request marked this run — the loop's cooperative stop
    /// signal, checked between LLM turns, tool calls, and command polls.
    async fn cancel_requested(&self) -> laravel::Result<bool> {
        let agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        Ok(agent_run.status == AgentStatus::Cancelled)
    }

    /// When the run was marked cancelled, records the terminal status (the
    /// cancel request sets the status; the loop adds the finish and reason)
    /// and reports true so the caller stops.
    async fn record_if_cancelled(&self) -> laravel::Result<bool> {
        let mut agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        if agent_run.status != AgentStatus::Cancelled {
            return Ok(false);
        }

        update!(agent_run {
            status: AgentStatus::Cancelled,
            result: Some("cancelled".to_owned()),
            finished_at: Some(laravel::now()),
        })
        .await?;

        AgentSessionAppended {
            agent_run_id: agent_run.id,
        }
        .dispatch()
        .await?;

        Ok(true)
    }

    async fn finish(&self, status: AgentStatus) -> laravel::Result<()> {
        let mut agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        // A cancelled session keeps its cancelled terminal status.
        if agent_run.status == AgentStatus::Cancelled {
            if agent_run.finished_at.is_none() {
                update!(agent_run {
                    finished_at: Some(laravel::now()),
                })
                .await?;
            }

            AgentSessionAppended {
                agent_run_id: agent_run.id,
            }
            .dispatch()
            .await?;

            return Ok(());
        }

        update!(agent_run {
            status: status,
            finished_at: Some(laravel::now()),
        })
        .await?;

        // An agent working a change request reports into its discussion, so
        // the handoff between user and agent stays in one place.
        if let Some(change_request_id) = agent_run.change_request_id
            && let Some(result) = &agent_run.result
        {
            let owner = agent_run.user().first_or_fail().await?;

            create!(IssueComment {
                change_request_id: Some(change_request_id),
                author: &owner,
                body: result,
            })
            .await?;
        }

        AgentSessionAppended {
            agent_run_id: agent_run.id,
        }
        .dispatch()
        .await?;

        Ok(())
    }

    async fn record(&self, seq: &mut i64, role: &str, blocks: &[Value], redactor: &Redactor) -> laravel::Result<()> {
        // The line is masked before insert and before broadcast.
        let content = redactor.mask(&serde_json::to_string(blocks)?);

        *seq += 1;

        create!(AgentSessionLine {
            agent_run_id: self.agent_run_id,
            sequence: *seq,
            role: role.to_owned(),
            content: content.clone(),
        })
        .await?;

        // Session streaming is best effort, like build logs.
        if let Err(error) = broadcast::private(format!("agent-runs.{}", self.agent_run_id))
            .send_now("session.appended", json!({ "role": role, "content": &content }))
            .await
        {
            tracing::warn!(agent_run_id = self.agent_run_id, %error, "couldn't stream the session line");
        }

        Ok(())
    }

    fn working_dir(&self, agent_run: &AgentRun) -> String {
        if let Some(change_request_id) = agent_run.change_request_id {
            crate::support::worktree_dir(change_request_id)
        } else if agent_run.file {
            // A duty agent works in its temporary worktree until its changes
            // file as a change request.
            crate::support::duty_worktree_dir(agent_run.id)
        } else if let Some(build_id) = agent_run.build_id {
            crate::support::build_dir(build_id)
        } else {
            crate::support::repository_dir(agent_run.repository_id)
        }
    }
}

/// The changed paths of a duty worktree, as `git status --porcelain` reports
/// them: untracked files expand individually.
async fn dir_status(dir: &str) -> laravel::Result<Vec<String>> {
    let result = Process::new(["git", "status", "--porcelain", "-uall"])
        .path(dir)
        .run()
        .await?
        .ensure_successful()?;

    Ok(result
        .output()
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect())
}

/// Commits everything in `dir` as `name <email>` and returns the new tip.
async fn commit_dir_as(dir: &str, message: &str, name: &str, email: &str) -> laravel::Result<String> {
    Process::new(["git", "add", "-A"])
        .path(dir)
        .run()
        .await?
        .ensure_successful()?;

    Process::new([
        "git",
        "-c",
        &format!("user.name={name}"),
        "-c",
        &format!("user.email={email}"),
        "commit",
        "-m",
        message,
    ])
    .path(dir)
    .run()
    .await?
    .ensure_successful()?;

    Ok(Process::new(["git", "rev-parse", "HEAD"])
        .path(dir)
        .run()
        .await?
        .ensure_successful()?
        .output()
        .trim()
        .to_owned())
}

/// The definition of one of kiln's internal agent tools, by name.
fn internal_tool(name: &str) -> Option<Value> {
    let definition = match name {
        "list_files" => json!({
            "name": "list_files",
            "description": "List the files in the working directory (two levels deep).",
            "input_schema": { "type": "object", "properties": {} },
        }),
        "read_file" => json!({
            "name": "read_file",
            "description": "Read one file from the working directory by relative path.",
            "input_schema": {
                "type": "object",
                "properties": { "path": { "type": "string" } },
                "required": ["path"],
            },
        }),
        "run_command" => json!({
            "name": "run_command",
            "description": "Run a shell command inside the working directory and get its output.",
            "input_schema": {
                "type": "object",
                "properties": { "command": { "type": "string" } },
                "required": ["command"],
            },
        }),
        "file_issue" => json!({
            "name": "file_issue",
            "description": "File an issue on the repository.",
            "input_schema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "body": { "type": "string" },
                },
                "required": ["title", "body"],
            },
        }),
        _ => return None,
    };

    Some(definition)
}

async fn next_issue_number(repository_id: u64) -> i64 {
    Issue::query()
        .filter(Issue::repository_id.eq(repository_id))
        .order_by(Issue::number.desc())
        .first()
        .await
        .ok()
        .flatten()
        .map_or(1, |issue| issue.number + 1)
}

fn truncate(output: &mut String, max_chars: usize) {
    let length = output.chars().count();

    if length > max_chars {
        *output = output.chars().skip(length - max_chars).collect();
    }
}
