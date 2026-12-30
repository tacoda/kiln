use laravel::broadcast;
use laravel::config::Section;
use laravel::mail;
use laravel::model::{create, update};
use laravel::process::{Process, ProcessResult, RunningProcess};
use laravel::queue::Queueable;
use laravel::stream::StreamExt;
use laravel::task;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::actions::{build_status, report};
use crate::config::llm::Llm;
use crate::events::BuildUpdated;
use crate::mail::BuildFailed;
use crate::models::{AgentRun, AgentStatus, Build, BuildArtifact, BuildOutput, BuildStatus, BuildStep, StepStatus};
use crate::services;
use crate::support::{Redactor, build_dir, repository_dir};
use crate::workflows::definition::{JobPlan, StepKind, StepPlan};
use crate::workflows::{AgentSession, FileOutcome};

/// Runs one build: fetches the repository, runs its commands or workflow
/// jobs, and reports the result back to any mirror. Workflow jobs win when
/// present; `commands` is the legacy fallback.
#[derive(Queueable)]
pub struct BuildPipeline {
    pub build_id: u64,
    pub commands: Vec<String>,
    /// Workflow jobs from the repository's YAML files; empty means legacy
    /// command mode.
    #[serde(default)]
    pub jobs: Vec<JobPlan>,
    /// Max commands running at once. Beta runners run 8, the stable pool runs 4.
    pub runner_limit: usize,
    /// Verbose builds keep every log line; sampled builds keep the tail only.
    pub verbose_logs: bool,
    /// The values a manual run carried, as `INPUT_*` environment variables
    /// for the steps.
    #[serde(default)]
    pub inputs: Option<serde_json::Value>,
}

#[workflow(name = "builds.pipeline")]
impl BuildPipeline {
    async fn handle(self, run: &Run, llm: Section<Llm>) -> laravel::Result<()> {
        run.step("report pending status", self.report_status("pending", "build queued"))
            .tries(3)
            .backoff([2.seconds(), 10.seconds()])
            .await?;

        let cancelled = run.step("prepare", self.prepare(run)).await?;

        if cancelled {
            return Ok(());
        }

        run.step("fetch source", self.fetch_source())
            .tries(3)
            .backoff([2.seconds(), 10.seconds()])
            .await?;

        if !self.jobs.is_empty() {
            self.run_jobs(run, &llm).await?;
        } else {
            // `task::map` returns the first step's error and cancels the other
            // in-flight commands, which fails the run and calls `failed` below.
            task::map(
                self.commands.iter().enumerate(),
                self.runner_limit,
                async |(index, command)| {
                    run.step(command_step_name(index), self.run_command(index, command.to_owned()))
                        .await
                },
            )
            .await?;
        }

        run.step("report success status", self.report_status("success", "build passed"))
            .tries(3)
            .backoff([2.seconds(), 10.seconds()])
            .await?;

        run.step("finish", self.finish(BuildStatus::Succeeded)).await?;

        Ok(())
    }

    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let mut build = Build::find_or_fail(self.build_id).await?;

        update!(build {
            status: BuildStatus::Failed,
            finished_at: Some(laravel::now()),
        })
        .await?;

        let repository = build.repository().first_or_fail().await?;

        // A step whose future the engine dropped mid-flight (a timeout, for
        // example) never marked its own row: running steps carry the failure
        // reason here, while steps that never started stay pending. Agent
        // sessions owned by this firing reach a terminal status too, so none
        // stay stuck running.
        let redactor = Redactor::for_repository(&repository).await?;
        let reason = redactor.mask(&error.to_string());

        let steps = BuildStep::query()
            .filter(BuildStep::build_id.eq(build.id))
            .get()
            .await?;

        for mut step in steps {
            if matches!(step.status, StepStatus::Running) {
                update!(step {
                    status: StepStatus::Failed,
                    output: Some(reason.clone()),
                    finished_at: Some(laravel::now()),
                })
                .await?;
            }
        }

        let agent_runs = AgentRun::query()
            .filter(AgentRun::build_id.eq(build.id) & AgentRun::status.eq(AgentStatus::Running))
            .get()
            .await?;

        for mut agent_run in agent_runs {
            update!(agent_run {
                status: AgentStatus::Failed,
                result: Some(reason.clone()),
                finished_at: Some(laravel::now()),
            })
            .await?;

            if let Err(dispatch_error) = (crate::events::AgentSessionAppended {
                agent_run_id: agent_run.id,
            })
            .dispatch()
            .await
            {
                tracing::warn!(agent_run_id = agent_run.id, %dispatch_error, "couldn't broadcast the session update");
            }
        }

        crate::actions::concurrency::release_and_start_next(&build).await?;

        if let Err(error) = (BuildUpdated { build_id: build.id }).dispatch().await {
            tracing::warn!(build_id = build.id, %error, "couldn't broadcast the build update");
        }

        if let Err(report_error) = report(&build, "failure", "build failed").await {
            tracing::warn!(build_id = build.id, %report_error, "couldn't report the failure to the mirror");
        }

        let owner = repository.user().first_or_fail().await?;

        mail::to(&owner.email)
            .send(BuildFailed {
                build_id: build.id,
                repository: repository.name.clone(),
                branch: build.branch.clone(),
                error: error.to_string(),
            })
            .await?;

        Ok(())
    }
}

impl BuildPipeline {
    async fn report_status(&self, state: &str, description: &str) -> laravel::Result<()> {
        let build = Build::find_or_fail(self.build_id).await?;

        build_status::report(&build, state, description).await
    }

    async fn prepare(&self, run: &Run) -> laravel::Result<bool> {
        let mut build = Build::find_or_fail(self.build_id).await?;

        if build.status == BuildStatus::Cancelled {
            return Ok(true);
        }

        update!(build {
            status: BuildStatus::Running,
            started_at: Some(laravel::now()),
            run_id: Some(run.id()),
        })
        .await?;

        let repository = build.repository().first_or_fail().await?;

        crate::actions::record_journey(
            &repository,
            "firing.started",
            &format!("firing #{} started on {}", build.id, build.branch),
            None,
            Some(&build),
            None,
            None,
        )
        .await?;

        // A workflow run's steps are its jobs' steps. A legacy command run
        // also records the fetch as its first step.
        let mut names: Vec<String> = Vec::new();

        if !self.jobs.is_empty() {
            for job in &self.jobs {
                names.extend(job.steps.iter().map(|step| step.name.clone()));
            }
        } else {
            names.push("fetch source".to_owned());
            names.extend((0..self.commands.len()).map(command_step_name));
        }

        for name in names {
            create!(BuildStep {
                build: &build,
                name,
                status: StepStatus::Pending,
            })
            .await?;
        }

        if let Err(error) = (BuildUpdated { build_id: build.id }).dispatch().await {
            tracing::warn!(build_id = build.id, %error, "couldn't broadcast the build update");
        }

        Ok(false)
    }

    async fn fetch_source(&self) -> laravel::Result<()> {
        let build = Build::find_or_fail(self.build_id).await?;
        let dir = build_dir(build.id);

        tokio::fs::remove_dir_all(&dir).await.ok();

        let mut process = Process::new([
            "git",
            "clone",
            "--branch",
            &build.branch,
            &repository_dir(build.repository_id),
            &dir,
        ])
        .timeout(10.minutes())
        .start()?;

        // The clone's output streams to the live log either way; a step row
        // is recorded only for a legacy command run (see `prepare`).
        let redactor = self.redactor().await?;

        if self.jobs.is_empty() {
            self.stream("fetch source", &mut process, &redactor).await?;
        } else {
            self.stream_live("fetch source", &mut process, &redactor).await?;
        }

        let result = process.wait().await?;

        if self.jobs.is_empty() {
            self.finish_step("fetch source", &result).await?;
        }

        result.ensure_successful()?;

        Ok(())
    }

    /// Runs the workflow's CI jobs in waves — jobs whose `needs` are all done
    /// run in parallel; a failed job fails the build — and returns the jobs
    /// that wait for a person: the deploy jobs behind their gate, and the
    /// jobs carrying a `kiln/person` step.
    /// Runs every job in `needs` waves. Plain jobs in a wave run in parallel;
    /// a gated or deploy job that is the only kind ready runs by itself, so the
    /// run can suspend at its gate without cancelling sibling jobs. Gated and
    /// deploy jobs stay in the graph: a job that needs one waits for it.
    async fn run_jobs(&self, run: &Run, llm: &Section<Llm>) -> laravel::Result<()> {
        let mut pending = self.jobs.clone();
        let mut done: Vec<String> = Vec::new();

        while !pending.is_empty() {
            let ready: Vec<JobPlan> = pending
                .extract_if(.., |job| job.needs.iter().all(|need| done.contains(need)))
                .collect();

            if ready.is_empty() {
                return Err(laravel::Error::msg(
                    "the workflow's `needs` have a cycle or name a missing job",
                ));
            }

            let (plain, gated): (Vec<JobPlan>, Vec<JobPlan>) = ready.into_iter().partition(|job| !is_gated(job));

            if !plain.is_empty() {
                task::map(plain.iter(), self.runner_limit, async |job| {
                    let step = run.step(format!("job {}", job.name), self.run_job(job, llm));

                    match job.timeout_minutes {
                        Some(minutes) => step.timeout((minutes as i64).minutes()).await,
                        None => step.await,
                    }
                })
                .await?;

                done.extend(plain.iter().map(|job| job.name.clone()));
                pending.extend(gated);
            } else {
                let job = gated.into_iter().next().expect("a ready gated job");

                if job.deploy {
                    self.run_deploy_job(run, &job, llm).await?;
                } else {
                    self.run_gated_job(run, &job, llm).await?;
                }

                done.push(job.name.clone());
            }
        }

        Ok(())
    }

    /// Runs a deploy job: its approval gate, then the job, then the record of
    /// what is live where.
    async fn run_deploy_job(&self, run: &Run, job: &JobPlan, llm: &Section<Llm>) -> laravel::Result<()> {
        run.step(format!("gate {}", job.name), self.gate_approval(job)).await?;

        let token = format!("builds.{}.deploy.{}", self.build_id, job.name);

        let decision = run.wait_for::<String>(token).await?;

        if decision != "approved" {
            return Err(laravel::Error::msg(format!(
                "the deploy job {} was rejected: {decision}",
                job.name
            )));
        }

        run.step(format!("job {}", job.name), self.run_job(job, llm)).await?;

        run.step(format!("record {}", job.name), self.record_deployment(job))
            .await?;

        Ok(())
    }

    /// Runs a job that carries a person step: its steps split at every gate
    /// into segments — the steps run, the gate suspends the run until
    /// someone with the gate's role decides, then the next segment runs.
    async fn run_gated_job(&self, run: &Run, job: &JobPlan, llm: &Section<Llm>) -> laravel::Result<()> {
        for segment in segments(job) {
            match segment {
                Segment::Steps { name, steps } => {
                    // The environment and the redactor are resolved inside the
                    // step: a workflow's queries belong inside a `run.step`.
                    run.step(name, self.run_segment(job, &steps, llm)).await?;
                }
                Segment::Gate { step, message, role } => {
                    run.step(step.name.clone(), self.open_person_gate(&step.name, &message, &role))
                        .await?;

                    let token = format!("builds.{}.person.{}", self.build_id, step.name);

                    let decision = run.wait_for::<String>(token).await?;

                    // The decision lands as its own recorded step: after a
                    // wait, every await belongs inside a step. A rejection
                    // fails the run from the top, the way the deploy gate
                    // does.
                    let rejected = run
                        .step(
                            format!("{} decision", step.name),
                            self.record_person_decision(&step.name, &decision),
                        )
                        .await?;

                    if rejected {
                        return Err(laravel::Error::msg(format!(
                            "the gate {} was rejected: {decision}",
                            step.name
                        )));
                    }
                }
            }
        }

        run.step(format!("results {}", job.name), self.collect_job_results(job))
            .await
    }

    /// Applies a decided gate: the step's row carries the decision, and the
    /// step records whether the run should fail on it.
    async fn record_person_decision(&self, name: &str, decision: &str) -> laravel::Result<bool> {
        if decision == "approved" {
            self.mark_step(name, StepStatus::Succeeded, "approved").await?;

            return Ok(false);
        }

        self.mark_step(name, StepStatus::Failed, decision).await?;

        Ok(true)
    }

    /// Opens a person gate: a pending decision row with the role it expects,
    /// and the step marked running while the run waits.
    async fn open_person_gate(&self, name: &str, message: &str, role: &str) -> laravel::Result<()> {
        let build = Build::find_or_fail(self.build_id).await?;

        create!(crate::models::DeployApproval {
            build: &build,
            job: name.to_owned(),
            role: Some(role.to_owned()),
            decision: "pending",
        })
        .await?;

        self.mark_step(name, StepStatus::Running, message).await?;

        Ok(())
    }

    /// Writes the deployment: the environment, the exact commit, the
    /// firing, and the person whose approval put it there.
    async fn record_deployment(&self, job: &JobPlan) -> laravel::Result<()> {
        let build = Build::find_or_fail(self.build_id).await?;

        let repository = build.repository().first_or_fail().await?;

        let approver = crate::models::DeployApproval::query()
            .filter(
                crate::models::DeployApproval::build_id.eq(build.id)
                    & crate::models::DeployApproval::job.eq(&job.name)
                    & crate::models::DeployApproval::decision.eq("approved"),
            )
            .first()
            .await?;

        let environment = job.environment.clone().unwrap_or_else(|| job.name.clone());

        let approver_id = approver.as_ref().and_then(|gate| gate.user_id);

        let approver_user = match approver_id {
            Some(user_id) => crate::models::User::find(user_id).await?,
            None => None,
        };

        laravel::model::create!(crate::models::Deployment {
            repository: &repository,
            build: &build,
            user_id: approver_id,
            environment: environment.clone(),
            sha: build.sha.clone(),
        })
        .await?;

        crate::actions::record_journey(
            &repository,
            "deployment.created",
            &format!("deployed {} to `{}`", &build.sha[..7.min(build.sha.len())], environment),
            None,
            Some(&build),
            None,
            approver_user.as_ref(),
        )
        .await?;

        Ok(())
    }

    /// Opens the approval gate for a deploy job: a pending row the approving
    /// person's decision is recorded on.
    async fn gate_approval(&self, job: &JobPlan) -> laravel::Result<()> {
        let build = Build::find_or_fail(self.build_id).await?;

        create!(crate::models::DeployApproval {
            build: &build,
            job: job.name.clone(),
            decision: "pending",
        })
        .await?;

        Ok(())
    }

    async fn run_job(&self, job: &JobPlan, llm: &Section<Llm>) -> laravel::Result<()> {
        let (envs, redactor) = self.job_envs(job).await?;

        self.run_steps(&job.steps, llm, &envs, &redactor).await?;

        self.collect_job_results(job).await
    }

    /// One gated job's segment of steps, run as one workflow step: the
    /// job's environment and redactor resolve first, then its steps.
    async fn run_segment(
        &self,
        job: &JobPlan,
        steps: &[crate::workflows::definition::StepPlan],
        llm: &Section<Llm>,
    ) -> laravel::Result<()> {
        let (envs, redactor) = self.job_envs(job).await?;

        self.run_steps(steps, llm, &envs, &redactor).await
    }

    /// The process environment a job's `run` steps carry: the manual run's
    /// inputs as `INPUT_*`, the named environment's variables as `ENV_*`
    /// (for a deploy job or a job that names `environment_vars`), and the
    /// outputs of the jobs it needs. Returns the redactor masking the
    /// repository's whole secret list, so a secret held by any environment
    /// of the repository is masked even in a job that never names it.
    async fn job_envs(&self, job: &JobPlan) -> laravel::Result<(Vec<(String, String)>, Redactor)> {
        let mut envs = self.input_env();
        let mut secrets = Vec::new();

        let build = Build::find_or_fail(self.build_id).await?;
        let repository = build.repository().first_or_fail().await?;

        let environment = job.environment.as_ref().or(job.environment_vars.as_ref());

        if let Some(environment) = environment
            && let Some(target) = crate::models::Environment::query()
                .filter(
                    crate::models::Environment::repository_id.eq(build.repository_id)
                        & crate::models::Environment::name.eq(environment),
                )
                .first()
                .await?
        {
            for (name, value, secret) in target.entries() {
                let key = format!("ENV_{}", name.to_ascii_uppercase().replace(['-', '.'], "_"));

                if secret {
                    secrets.push(value.clone());
                }

                envs.push((key, value));
            }
        }

        for (name, value) in self.needs_envs(job).await? {
            if crate::models::Environment::looks_secret(&name) {
                secrets.push(value.clone());
            }

            envs.push((name, value));
        }

        // The repository-wide secret list feeds the redactor; the job's own
        // secret values are folded in as well.
        let mut values = Redactor::secret_values(&repository).await?;

        values.extend(secrets);

        Ok((envs, Redactor::new(values)))
    }

    async fn needs_envs(&self, job: &JobPlan) -> laravel::Result<Vec<(String, String)>> {
        if job.needs.is_empty() {
            return Ok(Vec::new());
        }

        let outputs = BuildOutput::query()
            .filter(BuildOutput::build_id.eq(self.build_id))
            .get()
            .await?;

        Ok(outputs
            .into_iter()
            .filter(|output| job.needs.contains(&output.job))
            .map(|output| {
                (
                    format!("NEEDS_{}_{}", env_part(&output.job), env_part(&output.name)),
                    output.value,
                )
            })
            .collect())
    }

    async fn collect_job_results(&self, job: &JobPlan) -> laravel::Result<()> {
        let build = Build::find_or_fail(self.build_id).await?;

        for (name, path) in &job.outputs {
            let value = crate::support::artifact_store::read_text(self.build_id, path).await?;

            create!(BuildOutput {
                build: &build,
                job: job.name.clone(),
                name: name.clone(),
                value,
            })
            .await?;
        }

        if !job.artifacts.is_empty() {
            let uploaded = crate::support::artifact_store::upload(
                self.build_id,
                &job.name,
                &build_dir(self.build_id),
                &job.artifacts,
            )
            .await?;

            for (path, size) in uploaded {
                create!(BuildArtifact {
                    build: &build,
                    job: job.name.clone(),
                    path,
                    size,
                })
                .await?;
            }
        }

        Ok(())
    }

    async fn run_steps(
        &self,
        steps: &[crate::workflows::definition::StepPlan],
        llm: &Section<Llm>,
        envs: &[(String, String)],
        redactor: &Redactor,
    ) -> laravel::Result<()> {
        for step in steps {
            self.run_step(step, llm, envs, redactor).await?;
        }

        Ok(())
    }

    async fn run_step(
        &self,
        step: &crate::workflows::definition::StepPlan,
        llm: &Section<Llm>,
        envs: &[(String, String)],
        redactor: &Redactor,
    ) -> laravel::Result<()> {
        match &step.kind {
            StepKind::Run(command) => {
                self.run_named_command(&step.name, command.clone(), envs, redactor)
                    .await
            }
            StepKind::Agent {
                prompt,
                required,
                model,
                file,
            } => {
                self.run_agent_step(&step.name, prompt, *required, model.as_deref(), *file, llm)
                    .await
            }
            // Person steps never reach here: they gate the job's segments
            // in `run_gated_job`, where the run can suspend between steps.
            StepKind::Person { .. } => {
                let _ = llm;
                Err(laravel::Error::msg(format!(
                    "{}: a person step ran outside its gate",
                    step.name
                )))
            }
        }
    }

    /// An agent step dispatches an agent and stays running until the session
    /// reaches a terminal status, recording the outcome on the step: success
    /// with the agent's result, failure with its reason, or cancellation.
    /// Without a connected provider the step is skipped with a recorded
    /// notice, unless the workflow marks it required.
    async fn run_agent_step(
        &self,
        name: &str,
        prompt: &str,
        required: bool,
        model: Option<&str>,
        file: bool,
        llm: &Section<Llm>,
    ) -> laravel::Result<()> {
        let build = Build::find_or_fail(self.build_id).await?;

        // A cancelled firing dispatches no new agent work, not even on a
        // retry of this step.
        if build.status == BuildStatus::Cancelled {
            return Err(laravel::Error::msg(format!("{name}: the firing was cancelled")));
        }

        let repository = build.repository().first_or_fail().await?;
        let owner = repository.user().first_or_fail().await?;

        // A kiln/agent step resolves the repository's provider first, then
        // the repository owner's credential.
        let Some(credentials) = services::llm::resolve_for_repository(&repository, &owner, llm.clone()) else {
            if required {
                return Err(laravel::Error::msg(format!(
                    "{name}: required agent step but no LLM provider is connected"
                )));
            }

            self.mark_step(name, StepStatus::Succeeded, "skipped: no LLM provider connected")
                .await?;

            return Ok(());
        };

        let agent_run = create!(AgentRun {
            user: &owner,
            repository: &repository,
            build: &build,
            change_request_id: None,
            provider: "anthropic",
            model: credentials.model,
            prompt: prompt.to_owned(),
            status: AgentStatus::Running,
            file,
            input_tokens: 0,
            output_tokens: 0,
        })
        .await?;

        // A filing (duty) agent works in a temporary branch/worktree cut from
        // the default branch. The change request opens only once the session
        // actually changed files — never up front, so a no-change or failed
        // session leaves no empty change request behind.
        if file {
            let branch = crate::support::duty_branch(agent_run.id);
            let base = crate::support::default_branch(repository.id).await?;

            let prepared = async {
                crate::support::create_change_branch(repository.id, &branch, &base).await?;
                crate::support::attach_duty_worktree(repository.id, agent_run.id, &branch).await
            }
            .await;

            if let Err(error) = prepared {
                let _ = crate::support::remove_duty_worktree(repository.id, agent_run.id).await;
                let _ = crate::support::delete_branch(repository.id, &branch).await;

                self.mark_step(
                    name,
                    StepStatus::Failed,
                    &format!("agent run #{} could not start: {error}", agent_run.id),
                )
                .await?;

                return Err(error);
            }
        }

        self.mark_step(
            name,
            StepStatus::Running,
            &format!("agent run #{} started", agent_run.id),
        )
        .await?;

        let session = AgentSession {
            agent_run_id: agent_run.id,
        };

        let outcome = match session.execute(llm.clone(), model).await {
            Ok(outcome) => outcome,
            Err(error) => {
                let finished = AgentRun::find_or_fail(agent_run.id).await?;

                if finished.status == AgentStatus::Cancelled {
                    self.mark_step(
                        name,
                        StepStatus::Cancelled,
                        &format!("agent run #{} cancelled", agent_run.id),
                    )
                    .await?;

                    return Err(error);
                }

                // A failed duty agent leaves no change request: its temporary
                // branch and worktree are removed.
                if file {
                    let _ = session.cleanup_duty().await;
                }

                self.mark_step(
                    name,
                    StepStatus::Failed,
                    &format!("agent run #{} failed: {error}", agent_run.id),
                )
                .await?;

                return Err(error);
            }
        };

        let finished = AgentRun::find_or_fail(agent_run.id).await?;

        if finished.status == AgentStatus::Cancelled {
            if file {
                let _ = session.cleanup_duty().await;
            }

            self.mark_step(
                name,
                StepStatus::Cancelled,
                &format!("agent run #{} cancelled", agent_run.id),
            )
            .await?;

            return Err(laravel::Error::msg(format!(
                "{name}: agent run #{} was cancelled",
                agent_run.id
            )));
        }

        let summary = match &outcome {
            FileOutcome::Filed { number, .. } => {
                format!("agent run #{} filed change request #{number}", agent_run.id)
            }
            FileOutcome::NoChanges => format!("agent run #{}: no changes — no change request opened", agent_run.id),
            FileOutcome::NotFiling => finished
                .result
                .clone()
                .filter(|result| !result.trim().is_empty())
                .unwrap_or_else(|| format!("agent run #{} finished", agent_run.id)),
        };

        self.mark_step(name, StepStatus::Succeeded, &summary).await?;

        Ok(())
    }

    async fn mark_step(&self, name: &str, status: StepStatus, output: &str) -> laravel::Result<()> {
        let mut step = step_row(self.build_id, name).await?;

        // Step output is stored masked: a summary can carry an error string
        // or an agent result, and neither may hold a raw secret.
        let masked = self.redactor().await?.mask(output);

        update!(step {
            status,
            output: Some(masked),
            started_at: Some(laravel::now()),
            finished_at: Some(laravel::now()),
        })
        .await?;

        Ok(())
    }

    async fn run_named_command(
        &self,
        name: &str,
        command: String,
        envs: &[(String, String)],
        redactor: &Redactor,
    ) -> laravel::Result<()> {
        let mut step = step_row(self.build_id, name).await?;

        update!(step {
            status: StepStatus::Running,
            started_at: Some(laravel::now()),
        })
        .await?;

        // The command comes from the repository's owner, so `sh -c` is trusted
        // here; pass user input as separate arguments instead. The shell does
        // not inherit the application's environment.
        let mut process = crate::support::shell(&command)
            .path(build_dir(self.build_id))
            .timeout(30.minutes())
            .idle_timeout(15.minutes())
            .envs(envs.iter().cloned())
            .start()?;

        self.stream(name, &mut process, redactor).await?;

        let result = match process.wait().await {
            Ok(result) => result,
            Err(error) => {
                self.fail_step(name, &error, redactor).await?;

                return Err(error);
            }
        };

        self.finish_step(name, &result).await?;

        result.ensure_successful()?;

        Ok(())
    }

    async fn run_command(&self, index: usize, command: String) -> laravel::Result<()> {
        let name = command_step_name(index);

        let mut step = step_row(self.build_id, &name).await?;

        update!(step {
            status: StepStatus::Running,
            started_at: Some(laravel::now()),
        })
        .await?;

        let redactor = self.redactor().await?;

        // The command comes from the repository's owner, so `sh -c` is trusted
        // here; pass user input as separate arguments instead. The shell does
        // not inherit the application's environment.
        let mut process = crate::support::shell(&command)
            .path(build_dir(self.build_id))
            .timeout(30.minutes())
            .idle_timeout(15.minutes())
            .envs(self.input_env())
            .start()?;

        self.stream(&name, &mut process, &redactor).await?;

        let result = match process.wait().await {
            Ok(result) => result,
            Err(error) => {
                self.fail_step(&name, &error, &redactor).await?;

                return Err(error);
            }
        };

        self.finish_step(&name, &result).await?;

        result.ensure_successful()?;

        Ok(())
    }

    async fn finish(&self, status: BuildStatus) -> laravel::Result<()> {
        let mut build = Build::find_or_fail(self.build_id).await?;

        if build.status == BuildStatus::Cancelled {
            return Ok(());
        }

        update!(build {
            status: status,
            finished_at: Some(laravel::now()),
        })
        .await?;

        let (kind, summary) = match status {
            BuildStatus::Succeeded => ("firing.passed", format!("firing #{} passed", build.id)),
            _ => ("firing.failed", format!("firing #{} failed", build.id)),
        };

        crate::actions::record_journey(
            &build.repository().first_or_fail().await?,
            kind,
            &summary,
            None,
            Some(&build),
            None,
            None,
        )
        .await?;

        if let Err(error) = (BuildUpdated { build_id: build.id }).dispatch().await {
            tracing::warn!(build_id = build.id, %error, "couldn't broadcast the build update");
        }

        crate::actions::concurrency::release_and_start_next(&build).await?;

        Ok(())
    }

    /// The redactor for this build's repository: every secret value any
    /// execution context of the repository holds.
    async fn redactor(&self) -> laravel::Result<Redactor> {
        let build = Build::find_or_fail(self.build_id).await?;
        let repository = build.repository().first_or_fail().await?;

        Redactor::for_repository(&repository).await
    }

    async fn stream(&self, step_name: &str, process: &mut RunningProcess, redactor: &Redactor) -> laravel::Result<()> {
        let mut chunks = process.chunks();

        while let Some(chunk) = chunks.next().await {
            // The stream is masked before it is broadcast and before it is
            // appended to the step's stored output.
            let text = redactor.mask(&chunk.text());

            // Log streaming is best effort: a Reverb outage slows the
            // dashboard down, but the build itself must keep going.
            if let Err(error) = broadcast::private(format!("builds.{}", self.build_id))
                .send_now("log.appended", serde_json::json!({ "step": step_name, "text": text }))
                .await
            {
                tracing::warn!(build_id = self.build_id, %error, "couldn't stream the log line");
            }

            self.append_output(step_name, &text).await?;
        }

        Ok(())
    }

    /// Streams a process's output to the build's live log without recording a
    /// step row: plumbing (a workflow run's fetch) is not one of the run's
    /// steps. The output is still drained, so the process cannot block on a
    /// full pipe.
    async fn stream_live(
        &self,
        step_name: &str,
        process: &mut RunningProcess,
        redactor: &Redactor,
    ) -> laravel::Result<()> {
        let mut chunks = process.chunks();

        while let Some(chunk) = chunks.next().await {
            let text = redactor.mask(&chunk.text());

            // Log streaming is best effort: a Reverb outage slows the
            // dashboard down, but the build itself must keep going.
            if let Err(error) = broadcast::private(format!("builds.{}", self.build_id))
                .send_now("log.appended", serde_json::json!({ "step": step_name, "text": text }))
                .await
            {
                tracing::warn!(build_id = self.build_id, %error, "couldn't stream the log line");
            }
        }

        Ok(())
    }

    async fn append_output(&self, step_name: &str, text: &str) -> laravel::Result<()> {
        let mut step = step_row(self.build_id, step_name).await?;

        let mut output = step.output.clone().unwrap_or_default();
        output.push_str(text);

        if !self.verbose_logs {
            truncate_tail(&mut output, 4_000);
        }

        update!(step { output: output }).await?;

        Ok(())
    }

    async fn fail_step(&self, step_name: &str, error: &laravel::Error, redactor: &Redactor) -> laravel::Result<()> {
        let mut step = step_row(self.build_id, step_name).await?;

        update!(step {
            status: StepStatus::Failed,
            output: Some(redactor.mask(&format!("kiln: the command did not finish: {error}"))),
            finished_at: Some(laravel::now()),
        })
        .await?;

        Ok(())
    }

    async fn finish_step(&self, step_name: &str, result: &ProcessResult) -> laravel::Result<()> {
        let mut step = step_row(self.build_id, step_name).await?;

        let status = if result.successful() {
            StepStatus::Succeeded
        } else {
            StepStatus::Failed
        };

        update!(step {
            status: status,
            finished_at: Some(laravel::now()),
        })
        .await?;

        Ok(())
    }
}

async fn step_row(build_id: u64, name: &str) -> laravel::Result<BuildStep> {
    BuildStep::query()
        .filter(BuildStep::build_id.eq(build_id) & BuildStep::name.eq(name))
        .first_or_fail()
        .await
}

fn command_step_name(index: usize) -> String {
    format!("command {index}")
}

/// One piece of a gated job: a run of steps, or a person's gate.
enum Segment {
    Steps {
        name: String,
        steps: Vec<StepPlan>,
    },
    Gate {
        step: StepPlan,
        message: String,
        role: String,
    },
}

impl BuildPipeline {
    /// The manual run's inputs as `INPUT_*` environment variables: the
    /// input's name uppercased, its value stringified.
    fn input_env(&self) -> Vec<(String, String)> {
        let Some(serde_json::Value::Object(values)) = &self.inputs else {
            return Vec::new();
        };

        values
            .iter()
            .map(|(name, value)| {
                let env = format!("INPUT_{}", name.to_ascii_uppercase().replace(['-', '.'], "_"));

                (env, value_to_string(value))
            })
            .collect()
    }
}

fn value_to_string(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Bool(flag) => flag.to_string(),
        serde_json::Value::Number(number) => number.to_string(),
        other => other.to_string(),
    }
}

/// Whether a job suspends for a person: a deploy gate or a `kiln/person`
/// step.
fn is_gated(job: &JobPlan) -> bool {
    job.deploy
        || job
            .steps
            .iter()
            .any(|step| matches!(step.kind, StepKind::Person { .. }))
}

/// Splits a job at its person steps: the steps between gates run as
/// segments; each person step becomes a gate the run waits on. A job
/// without person steps is one segment.
fn segments(job: &JobPlan) -> Vec<Segment> {
    let mut segments = Vec::new();

    let mut pending: Vec<StepPlan> = Vec::new();

    for step in job.steps.clone() {
        match step.kind.clone() {
            StepKind::Person { message, role } => {
                if !pending.is_empty() {
                    let name = pending[0].name.clone();

                    segments.push(Segment::Steps {
                        name,
                        steps: std::mem::take(&mut pending),
                    });
                }

                segments.push(Segment::Gate { step, message, role });
            }
            _ => pending.push(step),
        }
    }

    if !pending.is_empty() {
        let name = pending[0].name.clone();

        segments.push(Segment::Steps { name, steps: pending });
    }

    segments
}

fn env_part(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}

fn truncate_tail(output: &mut String, max_chars: usize) {
    let length = output.chars().count();

    if length <= max_chars {
        return;
    }

    *output = output.chars().skip(length - max_chars).collect();
}
