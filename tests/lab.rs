use app::models::{Report, ReportStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_lab_lists_the_latest_reports(app: Application) -> laravel::Result<()> {
    create!(Report {
        name: "Reporte A",
        status: ReportStatus::Queued,
        progress: 0
    })
    .await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Lab")
        .has_count("reports", 1)
        .equals("reports.0.name", "Reporte A")
        .equals("queuedJobs", 0);

    Ok(())
}
