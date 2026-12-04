use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
///
/// The test base path is a per-process temporary directory, so the suite's
/// repositories, worktrees, and builds never touch the development
/// application's storage — both resolve `storage/<numeric-id>` paths, and
/// test runs would otherwise clobber real data.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    let base = test_base();

    crate::configure()
        .for_testing(base)
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

/// One base directory per test process, outside the project. The
/// environment files are copied in, since the framework reads `.env` from
/// the base path.
fn test_base() -> std::path::PathBuf {
    let base = std::env::temp_dir().join(format!("kiln-tests-{}", std::process::id()));

    std::fs::create_dir_all(base.join("storage")).expect("create the test base directory");

    for name in [".env", ".env.testing"] {
        let from = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name);

        if from.exists() {
            std::fs::copy(&from, base.join(name)).expect("copy the environment file");
        }
    }

    copy_tree(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("storage/test-skill-src"),
        &base.join("storage/test-skill-src"),
    );
    copy_tree(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/views"),
        &base.join("resources/views"),
    );

    base
}

fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
    if !from.exists() {
        return;
    }

    std::fs::create_dir_all(to).expect("create the fixture directory");

    for entry in std::fs::read_dir(from).expect("read the fixture directory") {
        let entry = entry.expect("read the fixture entry");
        let target = to.join(entry.file_name());

        if entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy the fixture file");
        }
    }
}
