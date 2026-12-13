use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::model::update;
use laravel::testing::prelude::*;
use spatie_permission::{HasRoles, PermissionRegistrar};

async fn roles() {
    let registrar = laravel::resolve::<PermissionRegistrar>().await.unwrap();
    registrar.find_or_create_role("user", "web", None).await.unwrap();
}

#[laravel::test]
async fn people_sign_up_with_google(app: Application) {
    roles().await;
    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Ana Horvat")
            .verified_email("ana@example.com"),
    );

    app.get("/auth/google/redirect").await.assert_redirect();
    social.assert_redirected(Provider::GOOGLE);

    let response = app.get("/auth/google/callback").await;
    response.assert_redirect_to("/dashboard");
    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    let user = User::first_where(User::email.eq("ana@example.com"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(user.provider_id.as_deref(), Some("google-123"));
    assert!(user.password.is_none());
    assert!(user.has_role("user").await.unwrap());
}

#[laravel::test]
async fn github_links_an_existing_account_by_its_verified_email(app: Application) {
    let user = User::factory().create().await.unwrap();
    let _social = social::fake().with(
        Provider::GITHUB,
        social::User::fake("github-7").verified_email(user.email.clone()),
    );

    app.get("/auth/github/callback").await.assert_redirect_to("/dashboard");

    let linked = User::find(user.id).await.unwrap().unwrap();
    assert_eq!(linked.provider_id.as_deref(), Some("github-7"));
    assert!(linked.password.is_some());
}

#[laravel::test]
async fn an_unverified_email_creates_no_account(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-9").unverified_email("someone@example.com"),
    );

    app.get("/auth/google/callback").await.assert_redirect_to("/login");

    assert!(
        User::first_where(User::email.eq("someone@example.com"))
            .await
            .unwrap()
            .is_none()
    );
}

#[laravel::test]
async fn cancelling_at_the_provider_returns_to_the_login_page(app: Application) {
    let _social = social::fake().denied(Provider::GOOGLE);

    app.get("/auth/google/callback").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_with_two_factor_authentication_must_pass_the_challenge(app: Application) {
    let mut user = User::factory().create().await.unwrap();
    update!(user {
        provider: Provider::GOOGLE,
        provider_id: "google-2fa",
        two_factor_secret: "secret",
        two_factor_confirmed_at: laravel::now(),
    })
    .await
    .unwrap();
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-2fa").verified_email(user.email.clone()),
    );

    let response = app.get("/auth/google/callback").await;
    response.assert_redirect_to("/two-factor-challenge");
    // Fortify finds the challenged user in the session (otherwise it redirects to /login).
    app.get("/two-factor-challenge")
        .with_cookies_from(&response)
        .await
        .assert_ok();
    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_redirect_contains("/login");
}
