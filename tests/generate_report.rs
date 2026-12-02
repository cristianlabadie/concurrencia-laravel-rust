use app::events::ReportUpdated;
use app::jobs::GenerateReport;
use app::models::{Report, ReportStatus};
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn generating_a_report_broadcasts_each_step_until_complete(app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let report = create!(Report {
        name: "Reporte A",
        status: ReportStatus::Queued,
        progress: 0
    })
    .await?;
    let id = report.id;

    app.job(GenerateReport { report }).await.assert_succeeded();

    let report = Report::find_or_fail(id).await?;
    assert_eq!(report.status, ReportStatus::Completed);
    assert_eq!(report.progress, 100);
    assert!(report.finished_at.is_some());

    broadcasts.assert_broadcasted_times::<ReportUpdated>(11);
    assert_eq!(broadcasts.broadcast_named("activity").len(), 2);

    Ok(())
}
