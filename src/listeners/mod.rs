use laravel::event::{Event, listener};
use spatie_suspicious_login::SuspiciousLoginDetected;

use crate::actions::audit;
use crate::events::ExampleEvent;
use crate::models::User;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

#[listener]
pub async fn record_suspicious_login(event: Event<SuspiciousLoginDetected>) -> laravel::Result<()> {
    let attempt = &event.0;
    let Some(id) = attempt
        .user_id
        .as_deref()
        .and_then(|id| serde_json::from_str::<i64>(id).ok())
    else {
        return Ok(());
    };

    if let Some(user) = User::find(id).await? {
        audit::suspicious_login(&user, attempt).await?;
    }

    Ok(())
}
