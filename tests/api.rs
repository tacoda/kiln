use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_the_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "kiln": env!("CARGO_PKG_VERSION") }));
}
