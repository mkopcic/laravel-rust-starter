use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use spatie_permission::{MiddlewareKind, PermissionMiddleware, PermissionRegistrar};

use crate::http::handlers::{admin, dashboard, settings, social, welcome};
use crate::models::User;

/// Auth routes (login, register, password reset, 2FA, profile and password updates) are
/// registered by Fortify, see `src/providers/fortify.rs`.
pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // Log in with Google or GitHub.
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/auth/{provider}/redirect", social::redirect);
        route.get("/auth/{provider}/callback", social::callback);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.get("/settings", settings::show);

        // Admin area: only users with the `admin` role.
        route
            .middleware(PermissionMiddleware::<User>::new(
                PermissionRegistrar::default(),
                MiddlewareKind::Role,
                ["admin"],
            ))
            .group(|route| {
                route.get("/admin/activity", admin::activity::index);
                route.get("/admin/health", spatie_health::web::page);
            });
    });

    route.fallback(async || laravel::abort(404));
}
