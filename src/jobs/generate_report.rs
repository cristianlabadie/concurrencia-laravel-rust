use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::task;

use crate::events::ReportUpdated;
use crate::models::{Report, ReportStatus};

pub const STEPS: i32 = 10;

#[derive(Queueable)]
pub struct GenerateReport {
    pub report: Report,
}

#[job]
impl GenerateReport {
    async fn handle(self) -> laravel::Result<()> {
        let mut report = self.report;

        update!(report {
            status: ReportStatus::Running,
            started_at: laravel::now()
        })
        .await?;
        ReportUpdated::from(&report).dispatch().await?;

        for step in 1..STEPS {
            task::sleep(400.milliseconds()).await;

            update!(report {
                progress: step * 100 / STEPS
            })
            .await?;
            ReportUpdated::from(&report).dispatch().await?;
        }

        task::sleep(400.milliseconds()).await;

        update!(report {
            status: ReportStatus::Completed,
            progress: 100,
            finished_at: laravel::now(),
        })
        .await?;
        ReportUpdated::from(&report).dispatch().await?;

        Ok(())
    }
}
