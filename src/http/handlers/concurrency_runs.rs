use std::time::{Duration, Instant};

use laravel::inertia;
use laravel::prelude::*;
use laravel::task;
use serde::Serialize;

const SERVICES: [(&str, u64); 6] = [
    ("Inventario", 600),
    ("Precios", 900),
    ("Envíos", 400),
    ("Reseñas", 700),
    ("Recomendaciones", 800),
    ("Pagos", 500),
];

#[laravel::input]
#[validate(anyone)]
pub struct NewConcurrencyRun {
    #[validate(required, between(1, 6))]
    pub limit: usize,
}

#[derive(Serialize)]
struct ServiceCall {
    service: &'static str,
    start_ms: u128,
    end_ms: u128,
}

pub async fn store(Valid(input): Valid<NewConcurrencyRun>) -> laravel::Result<Redirect> {
    let started = Instant::now();

    let calls = task::map(SERVICES, input.limit, async |(service, millis)| {
        let start = started.elapsed();
        task::sleep(Duration::from_millis(millis)).await;

        Ok::<_, laravel::Error>(ServiceCall {
            service,
            start_ms: start.as_millis(),
            end_ms: started.elapsed().as_millis(),
        })
    })
    .await?;

    inertia::flash(
        "concurrencyRun",
        serde_json::json!({
            "limit": input.limit,
            "total_ms": started.elapsed().as_millis(),
            "sequential_ms": SERVICES.iter().map(|(_, millis)| millis).sum::<u64>(),
            "calls": calls,
        }),
    )?;

    Ok(Redirect::back())
}
