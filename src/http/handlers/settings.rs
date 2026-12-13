use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

/// Profile, password and two-factor settings. The forms post to Fortify's routes.
pub async fn show(request: Request) -> laravel::Result<Page> {
    let user: User = request.user().await?.ok_or_else(|| laravel::abort(401))?;

    let two_factor_enabled = user.two_factor_confirmed_at.is_some();
    let two_factor_pending = user.two_factor_secret.is_some() && !two_factor_enabled;

    Ok(inertia::render(
        "settings/Index",
        props! { two_factor_enabled, two_factor_pending },
    ))
}
