use laravel::process::Process;

/// A shell process for repository, agent, or console commands.
///
/// The process does not inherit the application's environment: `APP_KEY`,
/// `DATABASE_URL`, provider keys, and ambient host credentials must never
/// reach a command or its logs. Inputs, environment targets, and secrets are
/// added explicitly by the caller.
pub fn shell(command: &str) -> Process {
    let mut process = Process::new(["sh", "-c", command])
        .without_inheriting_env()
        .env(
            "PATH",
            std::env::var("PATH").unwrap_or_else(|_| "/usr/local/bin:/usr/bin:/bin".to_owned()),
        )
        .env("HOME", std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_owned()))
        .env("LANG", "C.UTF-8");

    if let Ok(tmpdir) = std::env::var("TMPDIR") {
        process = process.env("TMPDIR", tmpdir);
    }

    process
}
