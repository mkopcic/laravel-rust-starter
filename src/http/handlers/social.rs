//! Log in with Google or GitHub (`laravel::auth::social`).

use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel_fortify::TwoFactorAuthenticatable;
use spatie_permission::HasRoles;

use crate::actions::activity::log_user_event;
use crate::http::handlers::dashboard;
use crate::models::User;

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn callback(
    Params(provider): Params<Provider>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(Redirect::to("/login")),
        Err(error) => return Err(error.into()),
    };

    let Some(user) = find_or_create_user(&profile).await? else {
        return Ok(Redirect::to("/login").with("status", "We couldn't confirm your email address."));
    };

    // Social login must not skip two-factor authentication: hand the user to Fortify's
    // challenge, using the same session keys as Fortify's own password login.
    if user.has_enabled_two_factor_authentication() {
        let session = request.session()?;
        session.put("login.id", user.id);
        session.put("login.remember", true);
        return Ok(Redirect::to("/two-factor-challenge"));
    }

    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

/// The user linked to this provider account, the user with its verified email (now linked),
/// or a new user. `None` when the provider did not verify the email address.
async fn find_or_create_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;

    if linked.is_some() {
        return Ok(linked);
    }

    // Only a verified address may link or create an account, or anyone could claim it.
    let Some(email) = profile.verified_email() else {
        return Ok(None);
    };

    if let Some(mut user) = User::first_where(User::email.eq(email)).await? {
        // Someone may have registered this address with their own password before its owner
        // came through the provider: drop that password.
        if user.email_verified_at.is_none() {
            update!(user {
                password: None,
                email_verified_at: laravel::now()
            })
            .await?;
        }

        if user.provider.is_none() {
            update!(user {
                provider: &profile.provider,
                provider_id: &profile.id
            })
            .await?;
            log_user_event(&user, "social-linked", &format!("Linked {} account", profile.provider)).await?;
        }

        return Ok(Some(user));
    }

    let user = create!(User {
        name: profile.name.as_deref().unwrap_or(email),
        email,
        email_verified_at: laravel::now(),
        provider: &profile.provider,
        provider_id: &profile.id,
    })
    .await?;

    user.assign_role("user").await?;
    log_user_event(&user, "registered", &format!("Registered with {}", profile.provider)).await?;

    Ok(Some(user))
}
