use laravel::inertia::{self, Page, props};
use spatie_activitylog::Activity;

/// The 50 newest activity log entries.
pub async fn index() -> laravel::Result<Page> {
    let activities = Activity::query().latest(Activity::id).limit(50).get().await?;

    Ok(inertia::render("admin/Activity", props! { activities }))
}
