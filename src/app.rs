use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use laravel_fortify::{Feature, FortifyConfig, TwoFactorOptions};
use spatie_permission::Role;

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::{providers, routes};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            // Auth: login, registration, password reset, profile, password, 2FA.
            providers.add(providers::fortify::provider());
            // Roles and permissions.
            providers.add(spatie_permission::service_provider::<User, Role>());
            // Activity log (registers its own `activity_log` migration).
            providers.add(spatie_activitylog::service_provider());
            // Health checks (registers its own `health_history` migration).
            providers.add(providers::health::provider());
        })
        .with_config(|config, _| {
            let fortify = config.section_mut::<FortifyConfig>();
            fortify.home = "/dashboard".to_owned();
            fortify.limiters.login = Some("login".to_owned());
            fortify.limiters.two_factor = Some("two-factor".to_owned());
            // Email verification and passkeys are off: turn them on when mail is configured
            // (see STARTER-KIT.md).
            fortify.features = vec![
                Feature::Registration,
                Feature::ResetPasswords,
                Feature::UpdateProfileInformation,
                Feature::UpdatePasswords,
                Feature::TwoFactorAuthentication(TwoFactorOptions::new().confirm(true).confirm_password(true)),
            ];
        })
        .with_auth(|auth, config| {
            auth.session::<model::Users<User>>();
            laravel_fortify::pages::<User>(auth, config);
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
            // The app runs behind nginx/Apache on the same server (see DEPLOYMENT.md).
            middleware.trust_proxies(["127.0.0.1"]);
        })
        .with_schedule(|schedule, _| {
            // health:check every minute, plus the schedule and queue heartbeats.
            spatie_health::integration::register_schedule(schedule);
        })
}

pub fn create() -> Application {
    configure().create()
}
