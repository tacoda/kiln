use std::collections::BTreeMap;

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

/// A parsed workflow file (`.kiln/workflows/*.toml`). Fields are typed
/// strictly: a wrong type or unknown key fails the parse with the file
/// named — a typo'd `environment` can never silently skip a gate.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowFile {
    pub name: Option<String>,
    #[serde(rename = "on")]
    pub trigger: On,
    #[serde(default)]
    pub jobs: BTreeMap<String, Job>,
}

/// Parses one workflow file, naming the file in any error so a broken file
/// fails the firing loudly.
pub fn parse(path: &str, text: &str) -> laravel::Result<WorkflowFile> {
    toml::from_str(text).map_err(|error| laravel::Error::msg(format!("{path}: {error}")))
}

/// The `on:` trigger: a single event, a list, or a map with options.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum On {
    Single(String),
    List(Vec<String>),
    Map(BTreeMap<String, OnOptions>),
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct OnOptions {
    pub branches: Option<Vec<String>>,
}

impl On {
    /// Whether a push to `branch` fires this trigger. `manual` never fires
    /// on a push.
    pub fn fires_on(&self, branch: &str) -> bool {
        match self {
            On::Single(trigger) => trigger_fires(trigger, branch, None),
            On::List(triggers) => triggers.iter().any(|trigger| trigger_fires(trigger, branch, None)),
            On::Map(map) => map
                .iter()
                .any(|(trigger, options)| trigger_fires(trigger, branch, Some(options))),
        }
    }
}

fn trigger_fires(trigger: &str, branch: &str, options: Option<&OnOptions>) -> bool {
    match trigger {
        "push" => options
            .and_then(|options| options.branches.as_ref())
            .is_none_or(|branches| branches.iter().any(|b| b == branch)),
        "change_request" | "pull_request" => branch.starts_with("change/"),
        _ => false,
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "string_or_list")]
    pub needs: Vec<String>,
    #[serde(default, deserialize_with = "string_or_name")]
    pub environment: Option<String>,
    #[serde(default)]
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub name: Option<String>,
    pub run: Option<String>,
    pub uses: Option<String>,
    #[serde(default)]
    pub with: BTreeMap<String, Value>,
    #[serde(default)]
    pub required: bool,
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
    /// Deploy jobs (a job with an `environment:`) run only on the trunk,
    /// after every CI job passed.
    pub deploy: bool,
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
    Agent { prompt: String, required: bool },
}

impl WorkflowFile {
    /// Turns the parsed jobs into an executable plan. Deploy jobs implicitly
    /// need every CI job when they don't declare `needs` themselves.
    pub fn into_job_plans(self, is_trunk: bool) -> laravel::Result<Vec<JobPlan>> {
        let ci_jobs: Vec<String> = self
            .jobs
            .iter()
            .filter(|(_, job)| job.environment.is_none())
            .map(|(name, _)| name.clone())
            .collect();

        let mut plans = Vec::new();

        for (name, job) in self.jobs {
            let deploy = job.environment.is_some();

            // Deploy jobs only run on the trunk, after CI passed.
            if deploy && !is_trunk {
                continue;
            }

            let needs = if job.needs.is_empty() && deploy {
                ci_jobs.clone()
            } else {
                job.needs
            };

            let mut steps = Vec::new();

            for (index, step) in job.steps.into_iter().enumerate() {
                steps.push(step_plan(&name, index, step)?);
            }

            plans.push(JobPlan {
                name,
                needs,
                deploy,
                steps,
            });
        }

        Ok(plans)
    }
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
