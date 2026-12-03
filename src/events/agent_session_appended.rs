use laravel::event::Event;

#[derive(Event)]
#[event(broadcast(private = "agent-runs.{agent_run_id}"))]
pub struct AgentSessionAppended {
    pub agent_run_id: u64,
}
