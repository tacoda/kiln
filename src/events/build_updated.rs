use laravel::event::Event;

#[derive(Event)]
#[event(broadcast(private = "builds.{build_id}"))]
pub struct BuildUpdated {
    pub build_id: u64,
}
