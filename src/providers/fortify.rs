//! The application's Fortify provider: `App\Providers\FortifyServiceProvider`.
//!
//! Fortify registers the auth routes and handlers (login, logout, registration, password reset,
//! profile and password updates, password confirmation and two-factor authentication). The
//! application supplies the pages, here as Inertia React pages in `resources/js/pages/auth`.

use laravel::http::IntoResponse;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, props};
use laravel_fortify::{FortifyServiceProvider, LoginRateLimiter, ResponseKind};

use crate::actions::fortify::{CreateNewUser, ResetUserPassword, UpdateUserPassword, UpdateUserProfileInformation};
use crate::config::services::SocialLogin;
use crate::models::User;

/// Fortify with the application's actions, Inertia pages and rate limiters.
pub fn provider() -> FortifyServiceProvider<User> {
    FortifyServiceProvider::<User>::new()
        .create_users_using(CreateNewUser)
        .update_user_profile_information_using(UpdateUserProfileInformation)
        .update_user_passwords_using(UpdateUserPassword)
        .reset_user_passwords_using(ResetUserPassword)
        // Pages
        .login_view_using(|_| Ok(inertia::render("auth/Login", social_providers()).into_response()))
        .register_view_using(|_| Ok(inertia::render("auth/Register", social_providers()).into_response()))
        .request_password_reset_link_view_using(|_| Ok(inertia::render("auth/ForgotPassword", ()).into_response()))
        .reset_password_view_using(|request| {
            let data = laravel_fortify::http::request_data(request);
            let token = data["route"]["token"].as_str().unwrap_or_default().to_owned();
            let email = data["query"]["email"].as_str().unwrap_or_default().to_owned();
            Ok(inertia::render("auth/ResetPassword", props! { token, email }).into_response())
        })
        .two_factor_challenge_view_using(|_| Ok(inertia::render("auth/TwoFactorChallenge", ()).into_response()))
        .confirm_password_view_using(|_| Ok(inertia::render("auth/ConfirmPassword", ()).into_response()))
        // After confirming the password (2FA management asks for it), go back to the page the user
        // came from, or to the settings page.
        .respond_with(ResponseKind::PasswordConfirmed, |request, _| {
            Ok(laravel_fortify::http::intended(request, "/settings").into_response())
        })
        // Rate limiters
        .limiter("login", |request| {
            Throttle::per_minute(5).by(LoginRateLimiter::throttle_key(request))
        })
        .limiter("two-factor", |request| {
            let id = request
                .session()
                .ok()
                .and_then(|session| session.get::<serde_json::Value>("login.id"))
                .map(|id| id.to_string())
                .unwrap_or_default();
            Throttle::per_minute(5).by(id)
        })
}

/// Props for the login and register pages: the "Continue with ..." buttons to show.
fn social_providers() -> inertia::Props {
    let providers = laravel::config().section::<SocialLogin>().providers();
    props! { socialProviders => providers }
}
