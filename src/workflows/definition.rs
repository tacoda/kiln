use std::collections::BTreeMap;

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

/// A parsed workflow file (`.kiln/workflows/*.toml`). Fields are typed
/// strictly: a wrong type or unknown key fails the parse with the file
/// named — a typo'd `environment` can never silently skip a gate. The file
/// also serializes back to its exact model, so the browser builder can
/// prefill its form from a parsed file and round-trip it.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Runs of this workflow sharing a group in one repository run one at a
    /// time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub concurrency: Option<String>,
    #[serde(rename = "on")]
    pub trigger: On,
    /// The values a manual run must supply: `[inputs.<name>]` in the file.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub inputs: BTreeMap<String, Input>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub jobs: BTreeMap<String, Job>,
    /// The explicit `[review]` table: the landing's review policy for the
    /// branch. Present means authoritative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review: Option<ReviewTable>,
}

/// The `[review]` table: how much review evidence a landing needs. Strict
/// like every other table — an unknown key or a wrong type fails the parse
/// with the file named.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewTable {
    /// Distinct non-author human approvals required at the current tip.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approvals: Option<u64>,
    /// Whether a succeeded agent report on the passing firing counts as one approval slot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<bool>,
}

/// Parses one workflow file, naming the file in any error so a broken file
/// fails the firing loudly. Beyond TOML's own strictness, the trigger names
/// and the input declarations are checked here — a typo'd trigger can never
/// silently never fire.
pub fn parse(path: &str, text: &str) -> laravel::Result<WorkflowFile> {
    let workflow: WorkflowFile =
        toml::from_str(text).map_err(|error| laravel::Error::msg(format!("{path}: {error}")))?;

    workflow
        .validate()
        .map_err(|error| laravel::Error::msg(format!("{path}: {error}")))?;

    Ok(workflow)
}

impl WorkflowFile {
    /// Checks what TOML's deserializer can't: that trigger names are known,
    /// a schedule carries a real cron, and each input's declaration agrees
    /// with itself.
    fn validate(&self) -> Result<(), String> {
        for (trigger, options) in self.trigger.named() {
            match trigger.as_str() {
                "push" | "change_request" | "pull_request" | "manual" => {}
                "schedule" => {
                    let cron = options
                        .and_then(|options| options.cron.as_deref())
                        .ok_or("the schedule trigger needs a cron — set `[on.schedule] cron = \"...\"`")?;

                    // A bare cron fires in UTC; a trailing timezone in the
                    // expression wins.
                    let mut options = cronexpr::ParseOptions::default();

                    options.fallback_timezone_option = cronexpr::FallbackTimezoneOption::UTC;

                    cronexpr::parse_crontab_with(cron, options)
                        .map_err(|error| format!("the schedule's cron {cron:?} doesn't parse: {error}"))?;
                }
                unknown => {
                    return Err(format!(
                        "unknown trigger {unknown:?} — expected push, change_request, manual, or schedule"
                    ));
                }
            }
        }

        if let Some(group) = &self.concurrency
            && (group.trim().is_empty() || group.len() > 100)
        {
            return Err("concurrency must be a non-empty name of at most 100 characters".to_owned());
        }

        if let Some(review) = &self.review
            && !matches!(review.approvals, Some(approvals) if approvals >= 1)
        {
            return Err("[review] approvals must be an integer >= 1".to_owned());
        }

        for name in self.inputs.keys() {
            if !name.is_empty()
                && name
                    .chars()
                    .next()
                    .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                continue;
            }

            return Err(format!(
                "input name {name:?} must start with a letter or underscore and hold letters, digits, dashes, or underscores — it becomes an INPUT_* environment variable"
            ));
        }

        for (name, input) in &self.inputs {
            input.validate().map_err(|error| format!("input {name:?}: {error}"))?;
        }

        Ok(())
    }

    /// Checks a manual run's inputs against the file's declarations: the
    /// names must be declared, the required ones present, and every value
    /// its declared type.
    pub fn validate_inputs(&self, provided: &serde_json::Map<String, Value>) -> Result<(), String> {
        for (name, value) in provided {
            let Some(input) = self.inputs.get(name) else {
                let declared = self
                    .inputs
                    .keys()
                    .map(|name| name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");

                let declared = if declared.is_empty() { "none" } else { &declared };

                return Err(format!("unknown input {name:?} — the workflow declares: {declared}"));
            };

            input.check(value)?;
        }

        for (name, input) in &self.inputs {
            if input.required && !provided.contains_key(name) {
                return Err(format!("the input {name:?} is required"));
            }
        }

        Ok(())
    }

    /// The workflow's concurrency group, when it declares one.
    pub fn concurrency(&self) -> Option<String> {
        self.concurrency.clone()
    }

    /// The crons of the file's schedule triggers, for the scheduler.
    pub fn schedules(&self) -> Vec<String> {
        self.trigger
            .named()
            .into_iter()
            .filter(|(trigger, _)| trigger == "schedule")
            .filter_map(|(_, options)| options.and_then(|options| options.cron.clone()))
            .collect()
    }

    /// Whether this file fires when a person runs it by hand.
    pub fn manual(&self) -> bool {
        self.trigger.named().iter().any(|(trigger, _)| trigger == "manual")
    }

    /// Why the browser builder's structured form cannot represent this file,
    /// or `None` when it can. A file with a shape the form drops (an unknown
    /// `uses`, extra `with` keys, a step or job display name, a job key the
    /// form's slug would rename, a run/person step carrying agent-only keys)
    /// opens in raw mode instead of being silently rewritten.
    pub fn form_unrepresentable(&self) -> Option<String> {
        for key in self.jobs.keys() {
            let slug_stable = !key.is_empty()
                && key
                    .chars()
                    .next()
                    .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
                && key
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

            if !slug_stable {
                return Some(format!(
                    "the job key {key:?} isn't a safe slug (lowercase letters, digits, dashes) — the form would rename it"
                ));
            }
        }

        for (key, job) in &self.jobs {
            if job.name.is_some() {
                return Some(format!(
                    "job {key:?} sets a display name — the form only edits the job key"
                ));
            }

            for (index, step) in job.steps.iter().enumerate() {
                if step.name.is_some() {
                    return Some(format!(
                        "job {key:?} step {index} sets a display name — the form only edits its command or prompt"
                    ));
                }

                match (&step.run, &step.uses) {
                    (Some(_), None) => {
                        if !step.with.is_empty() || step.required {
                            return Some(format!(
                                "job {key:?} step {index} is a run step with `with` keys or `required` — the form only supports those on agent steps"
                            ));
                        }
                    }
                    (None, Some(uses)) if uses == "kiln/agent" => {
                        for key in step.with.keys() {
                            if !matches!(key.as_str(), "prompt" | "model" | "file") {
                                return Some(format!(
                                    "job {key:?} step {index} passes {key:?} to kiln/agent — the form only supports prompt, model, and file"
                                ));
                            }
                        }

                        if !step.with.get("prompt").is_some_and(Value::is_string)
                            || step.with.get("model").is_some_and(|model| !model.is_string())
                            || step.with.get("file").is_some_and(|file| !file.is_boolean())
                        {
                            return Some(format!(
                                "job {key:?} step {index} has a non-string prompt/model or non-boolean file — the form can't represent it"
                            ));
                        }
                    }
                    (None, Some(uses)) if uses == "kiln/person" => {
                        for key in step.with.keys() {
                            if !matches!(key.as_str(), "message" | "role") {
                                return Some(format!(
                                    "job {key:?} step {index} passes {key:?} to kiln/person — the form only supports message and role"
                                ));
                            }
                        }

                        if !step.with.get("message").is_some_and(Value::is_string)
                            || step
                                .with
                                .get("role")
                                .is_some_and(|role| !matches!(role.as_str(), Some("read" | "write" | "admin")))
                        {
                            return Some(format!(
                                "job {key:?} step {index} has a non-string message or an unknown role — the form can't represent it"
                            ));
                        }
                    }
                    (None, Some(uses)) => {
                        return Some(format!(
                            "job {key:?} step {index} uses {uses:?} — the form only supports kiln/agent and kiln/person"
                        ));
                    }
                    _ => {
                        return Some(format!(
                            "job {key:?} step {index} needs exactly one of `run` or `uses` — the form can't represent it"
                        ));
                    }
                }
            }
        }

        None
    }
}

/// The `on:` trigger: a single event, a list, or a map with options.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum On {
    Single(String),
    List(Vec<String>),
    Map(BTreeMap<String, OnOptions>),
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OnOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branches: Option<Vec<String>>,
    /// The cron a schedule trigger fires on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cron: Option<String>,
}

impl On {
    /// Whether a push to `branch` fires this trigger. `manual` and
    /// `schedule` never fire on a push.
    pub fn fires_on(&self, branch: &str) -> bool {
        match self {
            On::Single(trigger) => trigger_fires(trigger, branch, None),
            On::List(triggers) => triggers.iter().any(|trigger| trigger_fires(trigger, branch, None)),
            On::Map(map) => map
                .iter()
                .any(|(trigger, options)| trigger_fires(trigger, branch, Some(options))),
        }
    }

    /// The trigger names with their options, however they were written: a
    /// bare name, a list, or a map. Validation reads this, not the syntax.
    pub fn named(&self) -> Vec<(String, Option<&OnOptions>)> {
        match self {
            On::Single(trigger) => vec![(trigger.clone(), None)],
            On::List(triggers) => triggers.iter().map(|trigger| (trigger.clone(), None)).collect(),
            On::Map(map) => map
                .iter()
                .map(|(trigger, options)| (trigger.clone(), Some(options)))
                .collect(),
        }
    }
}

/// One manual input: `[inputs.<name>]` with a type, an optional default,
/// and — for a choice — the choices a person picks from.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub r#type: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<String>>,
}

impl Input {
    /// Whether one provided value fits this input's declaration.
    fn check(&self, value: &Value) -> Result<(), String> {
        match (self.r#type.as_str(), value) {
            ("string", Value::String(_)) | ("number", Value::Number(_)) | ("boolean", Value::Bool(_)) => Ok(()),
            ("choice", Value::String(choice)) => {
                if self.choices.as_ref().is_some_and(|choices| choices.contains(choice)) {
                    Ok(())
                } else {
                    Err(format!("{choice:?} isn't one of the choices"))
                }
            }
            _ => Err(format!("expected a {}", self.r#type)),
        }
    }

    fn validate(&self) -> Result<(), String> {
        match self.r#type.as_str() {
            "string" | "number" | "boolean" => {}
            "choice" => {
                if self.choices.as_ref().is_none_or(|choices| choices.is_empty()) {
                    return Err("a choice input needs a non-empty `choices` list".to_owned());
                }
            }
            unknown => {
                return Err(format!(
                    "unknown type {unknown:?} — expected string, number, boolean, or choice"
                ));
            }
        }

        match (self.r#type.as_str(), &self.default) {
            (_, None) => {}
            ("string", Some(Value::String(_)))
            | ("number", Some(Value::Number(_)))
            | ("boolean", Some(Value::Bool(_))) => {}
            ("choice", Some(Value::String(default))) => {
                if !self.choices.as_ref().is_some_and(|choices| choices.contains(default)) {
                    return Err(format!("the default {default:?} isn't one of the choices"));
                }
            }
            (_, Some(_)) => return Err("the default doesn't match the input's type".to_owned()),
        }

        Ok(())
    }
}

impl WorkflowFile {
    /// Whether this file runs for the named firing kind on the branch: a
    /// push fires its `push` trigger (honouring the `branches` filter), a
    /// change request fires its `change_request`/`pull_request` trigger on
    /// any branch (the caller decides which branches are open request heads),
    /// a scheduled run matches a schedule trigger, a manual run matches
    /// `"manual"`.
    pub fn fires(&self, trigger: &str, branch: &str) -> bool {
        match trigger {
            "schedule" => !self.schedules().is_empty(),
            "manual" => self.manual(),
            "push" => self
                .trigger
                .named()
                .into_iter()
                .any(|(name, options)| name == "push" && trigger_fires(&name, branch, options)),
            "change_request" | "pull_request" => self
                .trigger
                .named()
                .into_iter()
                .any(|(name, _)| name == "change_request" || name == "pull_request"),
            _ => false,
        }
    }
}

fn trigger_fires(trigger: &str, branch: &str, options: Option<&OnOptions>) -> bool {
    match trigger {
        "push" => options
            .and_then(|options| options.branches.as_ref())
            .is_none_or(|branches| branches.iter().any(|b| b == branch)),
        // A change request's head branch fires the change_request trigger
        // whatever the branch is named; the caller gates it to open requests.
        "change_request" | "pull_request" => true,
        _ => false,
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "string_or_list", skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    #[serde(
        default,
        deserialize_with = "string_or_name",
        skip_serializing_if = "Option::is_none"
    )]
    pub environment: Option<String>,
    /// An environment whose variables a normal job receives without turning
    /// the job into a deploy gate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment_vars: Option<String>,
    /// Named values read from files after the job's steps, available to jobs
    /// that need this one as `NEEDS_<JOB>_<NAME>`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub outputs: BTreeMap<String, String>,
    /// Files or directories kept from the build directory after the job.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artifacts: Vec<String>,
    /// How long the job's plain steps may run before the run fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_minutes: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub with: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub required: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn string_or_list<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }

    Ok(match OneOrMany::deserialize(deserializer)? {
        OneOrMany::One(one) => vec![one],
        OneOrMany::Many(many) => many,
    })
}

fn string_or_name<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrName {
        Plain(String),
        Named { name: String },
    }

    Ok(match Option::<StringOrName>::deserialize(deserializer)? {
        Some(StringOrName::Plain(plain)) => Some(plain),
        Some(StringOrName::Named { name }) => Some(name),
        None => None,
    })
}

/// The executable plan for one firing: jobs with their steps, ready to run.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JobPlan {
    pub name: String,
    pub needs: Vec<String>,
    /// Deploy jobs (a job with an `environment:`) run only on the default
    /// branch, after every CI job passed.
    pub deploy: bool,
    /// The environment's name: the target whose variables the deploy's
    /// steps receive.
    pub environment: Option<String>,
    pub environment_vars: Option<String>,
    pub outputs: BTreeMap<String, String>,
    pub artifacts: Vec<String>,
    pub timeout_minutes: Option<u64>,
    pub steps: Vec<StepPlan>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StepPlan {
    pub name: String,
    pub kind: StepKind,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum StepKind {
    Run(String),
    Agent {
        prompt: String,
        required: bool,
        /// A model override for this step; the connection's model otherwise.
        model: Option<String>,
        /// Whether the agent's work files a change request: it works in a
        /// worktree cut from the base branch, and what it leaves behind lands as
        /// a change on the record.
        file: bool,
    },
    /// A person's decision mid-run: the pipeline waits until someone with
    /// the named role approves, or fails on a rejection.
    Person {
        message: String,
        role: String,
    },
}

impl WorkflowFile {
    /// Turns the parsed jobs into an executable plan. Deploy jobs implicitly
    /// need every CI job when they don't declare `needs` themselves.
    pub fn into_job_plans(self, is_default_branch: bool) -> laravel::Result<Vec<JobPlan>> {
        let ci_jobs: Vec<String> = self
            .jobs
            .iter()
            .filter(|(_, job)| job.environment.is_none())
            .map(|(name, _)| name.clone())
            .collect();

        let mut plans = Vec::new();

        for (name, job) in self.jobs {
            let deploy = job.environment.is_some();

            // Deploy jobs only run on the default branch, after CI passed.
            if deploy && !is_default_branch {
                continue;
            }

            let needs = if job.needs.is_empty() && deploy {
                ci_jobs.clone()
            } else {
                job.needs
            };

            for (output, path) in &job.outputs {
                validate_output_name(&name, output)?;
                validate_declared_path(&name, path)?;
            }

            for path in &job.artifacts {
                validate_declared_path(&name, path)?;
            }

            if job.timeout_minutes == Some(0) {
                return Err(laravel::Error::msg(format!(
                    "job {name}: timeout_minutes must be greater than zero"
                )));
            }

            let outputs = job.outputs;
            let artifacts = job.artifacts;
            let timeout_minutes = job.timeout_minutes;

            let mut steps = Vec::new();

            for (index, step) in job.steps.into_iter().enumerate() {
                steps.push(step_plan(&name, index, step)?);
            }

            plans.push(JobPlan {
                name,
                needs,
                deploy,
                environment: job.environment.clone(),
                environment_vars: job.environment_vars.clone(),
                outputs,
                artifacts,
                timeout_minutes,
                steps,
            });
        }

        Ok(plans)
    }
}

fn validate_output_name(job: &str, name: &str) -> laravel::Result<()> {
    let valid = !name.is_empty()
        && name
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');

    if valid {
        Ok(())
    } else {
        Err(laravel::Error::msg(format!(
            "job {job}: output {name:?} must start with a letter or underscore and hold letters, digits, dashes, or underscores"
        )))
    }
}

fn validate_declared_path(job: &str, path: &str) -> laravel::Result<()> {
    if path.is_empty() || path.starts_with('/') || path.contains("..") {
        return Err(laravel::Error::msg(format!(
            "job {job}: path {path:?} must be relative to the build directory and stay inside it"
        )));
    }

    Ok(())
}

fn step_plan(job: &str, index: usize, step: Step) -> laravel::Result<StepPlan> {
    let fallback_name = || {
        step.name.clone().unwrap_or_else(|| {
            if let Some(run) = &step.run {
                run.clone()
            } else {
                step.uses.clone().unwrap_or_else(|| format!("step {index}"))
            }
        })
    };

    let name = format!("{job} / {}", fallback_name());

    let kind = match (step.run, step.uses) {
        (Some(run), None) => StepKind::Run(run),
        (None, Some(uses)) if uses == "kiln/agent" => {
            let prompt = step
                .with
                .get("prompt")
                .and_then(Value::as_str)
                .ok_or_else(|| laravel::Error::msg(format!("{name}: the kiln/agent step needs a `with: prompt`")))?
                .to_owned();

            StepKind::Agent {
                prompt,
                required: step.required,
                model: step.with.get("model").and_then(Value::as_str).map(str::to_owned),
                file: step.with.get("file").and_then(Value::as_bool).unwrap_or(false),
            }
        }
        (None, Some(uses)) if uses == "kiln/person" => {
            let message = step
                .with
                .get("message")
                .and_then(Value::as_str)
                .ok_or_else(|| laravel::Error::msg(format!("{name}: the kiln/person step needs a `with: message`")))?
                .to_owned();

            let role = match step.with.get("role").and_then(Value::as_str) {
                None => "write",
                Some(role @ ("read" | "write" | "admin")) => role,
                Some(other) => {
                    return Err(laravel::Error::msg(format!(
                        "{name}: the kiln/person step's role must be read, write, or admin, not {other:?}"
                    )));
                }
            };

            StepKind::Person {
                message,
                role: role.to_owned(),
            }
        }
        (None, Some(uses)) => {
            return Err(laravel::Error::msg(format!("{name}: unsupported `uses: {uses}`")));
        }
        _ => {
            return Err(laravel::Error::msg(format!(
                "{name}: a step needs exactly one of `run` or `uses`"
            )));
        }
    };

    Ok(StepPlan { name, kind })
}
