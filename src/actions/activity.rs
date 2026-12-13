//! Activity log helper for the auth actions.

use spatie_activitylog::ActivityLog;

use crate::models::User;

/// Logs `description` with `event` for `user` (as both causer and subject).
pub async fn log_user_event(user: &User, event: &str, description: &str) -> laravel::Result<()> {
    let logger = laravel::resolve::<ActivityLog>().await?;
    logger
        .activity()
        .caused_by_model(user)?
        .performed_on_model(user)?
        .in_log("auth")
        .event(event)
        .log(description)
        .await?;
    Ok(())
}
