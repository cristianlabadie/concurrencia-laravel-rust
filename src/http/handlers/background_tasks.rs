use laravel::inertia;
use laravel::prelude::*;
use laravel::task;

use crate::actions::activity;

pub async fn store() -> laravel::Result<Redirect> {
    task::background(async {
        activity::record("task::background arrancó (3 s de trabajo)").await?;
        task::sleep(3.seconds()).await;
        activity::record("task::background terminó").await
    })?;

    inertia::flash("toast", "Respuesta enviada: el trabajo sigue en segundo plano")?;

    Ok(Redirect::back())
}
