use laravel::prelude::*;

use crate::http::handlers::{background_tasks, concurrency_runs, lab, reports};

pub fn routes(route: &mut Router) {
    route.get("/", lab::show);
    route.post("/concurrency-runs", concurrency_runs::store);
    route.post("/background-tasks", background_tasks::store);
    route.post("/reports", reports::store);

    route.fallback(async || laravel::abort(404));
}
