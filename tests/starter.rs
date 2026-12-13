use app::models::User;
use laravel::testing::prelude::*;
use spatie_activitylog::Activity;
use spatie_permission::{HasRoles, PermissionRegistrar};

async fn roles() {
    let registrar = laravel::resolve::<PermissionRegistrar>().await.unwrap();
    registrar.find_or_create_role("admin", "web", None).await.unwrap();
    registrar.find_or_create_role("user", "web", None).await.unwrap();
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_contains("/login");
    app.get("/settings").await.assert_redirect_contains("/login");
    app.get("/admin/activity").await.assert_redirect_contains("/login");
}

#[laravel::test]
async fn the_auth_pages_render(app: Application) {
    app.get("/login").await.assert_ok();
    app.get("/register").await.assert_ok();
    app.get("/forgot-password").await.assert_ok();
}

#[laravel::test]
async fn users_open_the_dashboard_and_settings(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.get("/dashboard").acting_as(&user).await.assert_ok();
    app.get("/settings").acting_as(&user).await.assert_ok();
}

#[laravel::test]
async fn only_admins_open_the_admin_area(app: Application) {
    roles().await;
    let user = User::factory().create().await.unwrap();
    user.assign_role("user").await.unwrap();
    let admin = User::factory().create().await.unwrap();
    admin.assign_role("admin").await.unwrap();

    app.get("/admin/activity").acting_as(&user).await.assert_status(403);
    app.get("/admin/health").acting_as(&user).await.assert_status(403);

    app.get("/admin/activity").acting_as(&admin).await.assert_ok();
    app.get("/admin/health").acting_as(&admin).await.assert_ok();
}

#[laravel::test]
async fn admins_run_the_health_checks_from_the_dashboard(app: Application) {
    roles().await;
    let admin = User::factory().create().await.unwrap();
    admin.assign_role("admin").await.unwrap();

    app.get("/admin/health?fresh")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Run checks now")
        .assert_see("Last checked");
}

#[laravel::test]
async fn registration_assigns_the_user_role_and_logs_activity(app: Application) {
    roles().await;

    app.post("/register")
        .form(json!({
            "name": "Test",
            "email": "new@example.com",
            "password": "Lozinka123!",
            "password_confirmation": "Lozinka123!",
        }))
        .await
        .assert_redirect_contains("/dashboard");

    let user = User::first_where(User::email.eq("new@example.com"))
        .await
        .unwrap()
        .unwrap();
    assert!(user.has_role("user").await.unwrap());

    let activities = Activity::query().get().await.unwrap();
    assert_eq!(activities.len(), 1);
    assert_eq!(activities[0].event.as_deref(), Some("registered"));
}
