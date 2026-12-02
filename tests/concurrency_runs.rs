use laravel::testing::prelude::*;

#[laravel::test]
async fn a_run_reports_the_timeline_of_every_service(app: Application) {
    app.post("/concurrency-runs")
        .from("/")
        .json(json!({ "limit": 6 }))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Lab")
        .flash("concurrencyRun.limit", 6)
        .flash("concurrencyRun.sequential_ms", 3900)
        .has_flash("concurrencyRun.total_ms")
        .has_flash("concurrencyRun.calls.5");
}

#[laravel::test]
async fn the_limit_must_be_between_one_and_six(app: Application) {
    app.post("/concurrency-runs")
        .json(json!({ "limit": 7 }))
        .await
        .assert_invalid(&["limit"]);
}
