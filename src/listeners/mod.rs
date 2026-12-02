use laravel::event::{Event, listener};

use crate::actions::activity;
use crate::events::ReportUpdated;
use crate::models::ReportStatus;

#[listener]
pub async fn announce_report_progress(event: Event<ReportUpdated>) -> laravel::Result<()> {
    match event.status {
        ReportStatus::Running if event.progress == 0 => activity::record(format!("Worker tomó «{}»", event.name)).await,
        ReportStatus::Completed => activity::record(format!("«{}» completado", event.name)).await,
        _ => Ok(()),
    }
}
