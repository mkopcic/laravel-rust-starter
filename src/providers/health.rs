//! Spatie Health: which checks run, for `health:check`, the scheduler and the admin dashboard.

use std::sync::Arc;

use spatie_health::checks::{DatabaseCheck, DebugModeCheck, EnvironmentCheck, LaravelDatabase, UsedDiskSpaceCheck};
use spatie_health::integration::{HealthFactory, service_provider};
use spatie_health::{Check, Health};

/// The Health provider with the application's checks.
pub fn provider() -> impl laravel::foundation::ServiceProvider {
    service_provider(HealthFactory(Arc::new(|| {
        let mut health = Health::configured()?;
        health.checks([
            DatabaseCheck::new(Arc::new(LaravelDatabase)).registered(),
            UsedDiskSpaceCheck::new().registered(),
            DebugModeCheck::new().registered(),
            EnvironmentCheck::new().registered(),
        ])?;
        Ok(health)
    })))
}
