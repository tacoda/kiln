use laravel::broadcast;
use laravel::config::Section;
use laravel::model::{create, update};
use laravel::process::Process;
use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};
use serde_json::{Value, json};

use crate::config::llm::Llm;
use crate::events::AgentSessionAppended;
use crate::models::{AgentRun, AgentSessionLine, AgentStatus, Issue};
use crate::services::{self, llm};

const MAX_EXCHANGES: usize = 12;
const TOOL_OUTPUT_LIMIT: usize = 4_000;

/// Runs one agent session: a tool-use loop against the LLM provider, with
/// every exchange recorded on the run's session and streamed live.
#[derive(Queueable)]
pub struct AgentSession {
    pub agent_run_id: u64,
}

#[workflow(name = "agents.session")]
impl AgentSession {
    async fn handle(self, run: &Run, llm: Section<Llm>) -> laravel::Result<()> {
        run.step("agent session", self.converse(llm)).await?;

        run.step("finish", self.finish(AgentStatus::Succeeded)).await?;

        Ok(())
    }

    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let mut agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        update!(agent_run {
            status: AgentStatus::Failed,
            result: Some(error.to_string()),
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
    async fn converse(&self, llm: Section<Llm>) -> laravel::Result<()> {
        let mut agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        let owner = agent_run.user().first_or_fail().await?;

        update!(agent_run {
            status: AgentStatus::Running,
            started_at: Some(laravel::now()),
        })
        .await?;

        let Some(credentials) = services::llm::resolve(&owner, llm) else {
            laravel::abort!(
                409,
                "no LLM provider connected: add one on the settings page or set ANTHROPIC_API_KEY"
            );
        };

        update!(agent_run {
            model: credentials.model.clone()
        })
        .await?;

        let system = "You are a kiln agent: you inspect a build of a git repository \
            and answer the dispatcher's prompt. Use the tools to look around. \
            Be concise and concrete.";

        let mut messages = vec![json!({
            "role": "user",
            "content": format!(
                "{}\n\nThe build's working directory is {}.",
                agent_run.prompt,
                self.working_dir(&agent_run),
            ),
        })];

        let tools = json!([
            {
                "name": "list_files",
                "description": "List the files in the build directory (two levels deep).",
                "input_schema": { "type": "object", "properties": {} },
            },
            {
                "name": "read_file",
                "description": "Read one file from the build directory by relative path.",
                "input_schema": {
                    "type": "object",
                    "properties": { "path": { "type": "string" } },
                    "required": ["path"],
                },
            },
            {
                "name": "run_command",
                "description": "Run a shell command inside the build directory and get its output.",
                "input_schema": {
                    "type": "object",
                    "properties": { "command": { "type": "string" } },
                    "required": ["command"],
                },
            },
            {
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
            },
        ]);

        let mut seq: i64 = 0;

        for _ in 0..MAX_EXCHANGES {
            let (blocks, stop) = llm::messages(&credentials, system, &messages, &tools).await?;

            messages.push(json!({ "role": "assistant", "content": blocks }));

            self.record(&mut seq, "assistant", &blocks).await?;

            if stop == "end_turn" {
                let result = blocks.iter().filter_map(llm::block_text).collect::<Vec<_>>().join("\n");

                let mut agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

                update!(agent_run { result: Some(result) }).await?;

                return Ok(());
            }

            let mut results = Vec::new();

            for block in &blocks {
                let Some((id, name, input)) = llm::block_tool_use(block) else {
                    continue;
                };

                let output = self.execute_tool(&agent_run, &name, &input).await;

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

            self.record(&mut seq, "tool", &results).await?;
        }

        Err(laravel::Error::msg(
            "the agent hit its exchange limit without answering",
        ))
    }

    async fn execute_tool(&self, agent_run: &AgentRun, name: &str, input: &Value) -> String {
        let dir = self.working_dir(agent_run);

        match name {
            "list_files" => self.tool_list_files(&dir).await,
            "read_file" => {
                self.tool_read_file(&dir, input["path"].as_str().unwrap_or_default())
                    .await
            }
            "run_command" => {
                self.tool_run_command(&dir, input["command"].as_str().unwrap_or_default())
                    .await
            }
            "file_issue" => {
                self.tool_file_issue(
                    agent_run,
                    input["title"].as_str().unwrap_or_default(),
                    input["body"].as_str().unwrap_or_default(),
                )
                .await
            }
            _ => format!("unknown tool {name}"),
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

    async fn tool_run_command(&self, dir: &str, command: &str) -> String {
        let result = Process::new(["sh", "-c", command])
            .path(dir)
            .idle_timeout(2.minutes())
            .run()
            .await;

        match result {
            Ok(result) => {
                let mut output = result.output().to_string();

                if result.failed() {
                    output.push_str(result.error_output().as_ref());
                }

                truncate(&mut output, TOOL_OUTPUT_LIMIT);

                output
            }
            Err(error) => format!("the command failed to start: {error}"),
        }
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

    async fn finish(&self, status: AgentStatus) -> laravel::Result<()> {
        let mut agent_run = AgentRun::find_or_fail(self.agent_run_id).await?;

        update!(agent_run {
            status: status,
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

    async fn record(&self, seq: &mut i64, role: &str, blocks: &[Value]) -> laravel::Result<()> {
        let content = serde_json::to_string(blocks)?;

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
        match agent_run.build_id {
            Some(build_id) => crate::support::build_dir(build_id),
            None => crate::support::repository_dir(agent_run.repository_id),
        }
    }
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
