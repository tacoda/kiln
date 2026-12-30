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

/// A stale write: the worktree file's current content version no longer
/// matches the version the editor loaded, so the write is refused instead of
/// silently clobbering the newer content. Carries the current version so the
/// client can offer "reload latest" or "overwrite with my version".
#[derive(Debug, thiserror::Error, Status)]
#[error("{message}")]
#[status(409)]
pub struct VersionConflict {
    pub message: String,
    pub path: String,
    pub loaded_version: Option<String>,
    pub current_version: Option<String>,
}

/// Builds the stale-write refusal. A `None` current version means the file
/// vanished outside the editor.
pub fn version_conflict(path: &str, loaded: Option<String>, current: Option<String>) -> VersionConflict {
    let message = match &current {
        Some(version) => format!(
            "{path} changed on disk since it was opened — current version {version}. It may have been changed outside the editor by another person, an agent, or the console"
        ),
        None => format!("{path} no longer exists on disk — it was deleted or moved outside the editor"),
    };

    VersionConflict {
        message,
        path: path.to_owned(),
        loaded_version: loaded,
        current_version: current,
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
