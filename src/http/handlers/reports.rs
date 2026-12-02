use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::queue;

use crate::actions::activity;
use crate::jobs::GenerateReport;
use crate::models::{Report, ReportStatus};

#[laravel::input]
#[validate(anyone)]
pub struct NewReports {
    #[validate(required, between(1, 10))]
    pub count: usize,
}

pub async fn store(Valid(input): Valid<NewReports>) -> laravel::Result<Redirect> {
    let batch = laravel::now().strftime("%H:%M:%S").to_string();
    let mut jobs = Vec::with_capacity(input.count);

    for number in 1..=input.count {
        let report = create!(Report {
            name: format!("Lote {batch} · {number}/{}", input.count),
            status: ReportStatus::Queued,
            progress: 0,
        })
        .await?;

        jobs.push(GenerateReport { report });
    }

    queue::bulk(jobs).await?;
    activity::record(format!("{} job(s) encolados", input.count)).await?;

    inertia::flash("toast", format!("{} reporte(s) en cola", input.count))?;

    Ok(Redirect::back())
}
