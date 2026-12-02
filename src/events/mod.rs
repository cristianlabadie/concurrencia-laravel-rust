use laravel::event::Event;

use crate::models::{Report, ReportStatus};

// Published immediately: queued broadcasts would wait behind the report jobs occupying the worker...
#[derive(Event)]
#[event(broadcast(public = "reports", immediately))]
pub struct ReportUpdated {
    pub report_id: i64,
    pub name: String,
    pub status: ReportStatus,
    pub progress: i32,
}

impl From<&Report> for ReportUpdated {
    fn from(report: &Report) -> Self {
        Self {
            report_id: report.id,
            name: report.name.clone(),
            status: report.status,
            progress: report.progress,
        }
    }
}
