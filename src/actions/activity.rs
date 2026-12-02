use laravel::broadcast;
use serde_json::json;

/// Pushes a line to every browser watching the activity feed, without going through the queue.
pub async fn record(message: impl Into<String>) -> laravel::Result<()> {
    broadcast::public("activity")
        .send_now(
            "activity",
            json!({ "message": message.into(), "at": laravel::now().timestamp() }),
        )
        .await
}
