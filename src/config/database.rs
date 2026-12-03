use laravel::config;
use laravel::config::Env;
use laravel::config::database::{ConnectionConfig, Database};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres:kiln@127.0.0.1:5432/kiln"),
        )
        .apply_env(env);

    database
}
