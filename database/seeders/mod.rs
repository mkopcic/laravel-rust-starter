use laravel::db::seeder;
use laravel::model::create;
use spatie_permission::{HasRoles, PermissionRegistrar};

use crate::models::User;

/// Roles `admin` and `user`, an admin account and a regular test account.
///
/// Change the admin's email and password before using this outside local development.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    registrar.find_or_create_role("admin", "web", None).await?;
    registrar.find_or_create_role("user", "web", None).await?;

    let admin = create!(User::factory() {
        name: "Admin",
        email: "admin@example.com",
    })
    .await?;
    admin.assign_role("admin").await?;

    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;
    user.assign_role("user").await?;

    Ok(())
}
