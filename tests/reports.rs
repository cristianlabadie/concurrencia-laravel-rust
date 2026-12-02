use app::jobs::GenerateReport;
use app::models::{Report, ReportStatus};
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn creating_reports_queues_one_job_each(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    app.post("/reports")
        .from("/")
        .json(json!({ "count": 3 }))
        .await
        .assert_redirect_back();

    queue.assert_pushed_times::<GenerateReport>(3);
    assert_eq!(
        Report::query()
            .filter(Report::status.eq(ReportStatus::Queued))
            .count()
            .await?,
        3
    );

    Ok(())
}

#[laravel::test]
async fn background_tasks_respond_before_the_work_finishes(app: Application) {
    app.post("/background-tasks").from("/").await.assert_redirect_back();
}
