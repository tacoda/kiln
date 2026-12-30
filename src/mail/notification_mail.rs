use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "{repository}: {summary}")]
pub struct NotificationMail {
    pub repository: String,
    pub summary: String,
    /// The absolute URL of the item the notification is about.
    pub url: Option<String>,
}
