use laravel::foundation::ApplicationBuilder;
use laravel::http::IntoResponse;
use laravel::{Application, inertia, model};

use crate::http::middleware::{EnsureActiveAccount, HandleInertiaRequests};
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
                // The session choke point for disabled accounts (L5): it runs
                // on every web request, after the session middleware.
                web.append(EnsureActiveAccount);
            });
        })
        .with_config(|config, env| {
            // K8: sessions live in the database (SESSION_DRIVER=database
            // in .env.example), so the admin slice can observe and delete
            // session rows. The test harness's memory default is overridden
            // here, for testing only, so the same code path runs in tests.
            if env.get::<String>("APP_ENV").as_deref() == Some("testing") {
                config.session.driver = laravel::config::session::Driver::Database;
            }
        })
        .with_errors(|errors, _| {
            // A refusal from an action fired on a page (an Inertia visit) goes
            // back to that page with the reason flashed inline, so the entered
            // input and the page's context stay put. Direct navigation and
            // non-Inertia clients keep the dedicated error page / JSON.
            errors.render(|refusal: &support::Refusal, request, status| {
                let inertia = request.inertia()?;

                if request.method() != laravel::http::Method::GET && request.header("x-inertia").is_some() {
                    inertia.flash("error", refusal.to_string());

                    // The entered input is flashed too, so the page the user
                    // lands back on can restore it.
                    return Some(
                        laravel::http::Redirect::back()
                            .status(303)
                            .with_input(request)
                            .into_response(),
                    );
                }

                // The default error page shows a 4xx's status phrase; a refusal
                // carries the reason a person can act on, so the page renders the
                // Error component with the message the refusal came with.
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

            // A server failure never leaks its internals on a page, not even in
            // debug mode: the detail is logged server-side (failures are
            // reported automatically) and the page gets the bare reason phrase.
            errors.respond(|response, _error, request| {
                let status = response.status();

                if !status.is_server_error() || request.expects_json() {
                    return response;
                }

                let Some(inertia) = request.inertia() else {
                    return response;
                };

                laravel::http::Response::new((
                    status,
                    inertia.render(
                        "Error",
                        inertia::props! {
                            error => serde_json::json!({
                                "status": status.as_u16(),
                                "message": status.canonical_reason().unwrap_or("Server Error"),
                            }),
                        },
                    ),
                ))
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
