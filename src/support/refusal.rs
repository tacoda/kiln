use laravel::errors::Status;

/// A decision the kiln refuses, carrying the reason a person can act on.
/// The error page shows the reason instead of the bare status phrase.
#[derive(Debug, thiserror::Error, Status)]
#[error("{message}")]
#[status(409)]
pub struct Refusal {
    pub message: String,
}

/// A client-facing refusal: the kiln considered the request and said no.
pub fn refused(message: impl Into<String>) -> Refusal {
    Refusal {
        message: message.into(),
    }
}
#[test]
fn refusal_survives_the_error_conversion() {
    let error: laravel::Error = crate::support::refused("no").into();
    assert!(
        error.downcast_ref::<crate::support::Refusal>().is_some(),
        "type: {}",
        error.type_name()
    );
}
