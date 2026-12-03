use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Build {build_id} failed on {repository}")]
pub struct BuildFailed {
    pub build_id: u64,
    pub repository: String,
    pub branch: String,
    pub error: String,
}
