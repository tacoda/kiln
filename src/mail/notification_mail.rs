use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "{repository}: {summary}")]
pub struct NotificationMail {
    pub repository: String,
    pub summary: String,
    pub change_request_id: Option<u64>,
    pub build_id: Option<u64>,
}
