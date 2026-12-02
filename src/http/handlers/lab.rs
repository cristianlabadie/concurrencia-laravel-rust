use laravel::broadcast::Channel;
use laravel::db;
use laravel::inertia::{self, LiveListener, Page, props};
use laravel::prelude::*;

use crate::events::ReportUpdated;
use crate::models::Report;

pub async fn show() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Lab",
        props! {
            reports => inertia::lazy(async || Report::query().latest(Report::id).limit(8).get().await)
                .live(report_updates()?)
                .throttle(250.milliseconds()),
            queuedJobs => inertia::lazy(async || db::table("jobs").count().await)
                .live(report_updates()?)
                .throttle(250.milliseconds()),
        },
    ))
}

fn report_updates() -> laravel::Result<Vec<LiveListener>> {
    Ok(inertia::on_channel::<ReportUpdated>(Channel::public("reports")?))
}
