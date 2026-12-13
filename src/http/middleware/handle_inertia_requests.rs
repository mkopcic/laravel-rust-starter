use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;
use spatie_permission::HasRoles;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let is_admin = match &user {
            Some(user) => user.has_role("admin").await?,
            None => false,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user, "is_admin": is_admin }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
