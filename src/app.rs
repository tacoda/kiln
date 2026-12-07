use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;
use crate::support;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .routes(routes::git::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_errors(|errors, _| {
            // The default error page shows a 4xx's status phrase; a refusal
            // carries the reason a person can act on, so the page renders the
            // Error component with the message the refusal came with.
            // Non-Inertia requests fall back to the default rendering.
            errors.render(|refusal: &support::Refusal, request, status| {
                let inertia = request.inertia()?;

                Some(laravel::http::Response::new((
                    status,
                    inertia.render(
                        "Error",
                        inertia::props! {
                            error => serde_json::json!({
                                "status": status.as_u16(),
                                "message": refusal.to_string(),
                            }),
                        },
                    ),
                )))
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
