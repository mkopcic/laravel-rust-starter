use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Credentials of the social login providers. A provider is offered on the login and register
/// pages only with both its client ID and secret (without them its routes return 404).
#[derive(Debug, Clone, Section)]
pub struct SocialLogin {
    #[env("GOOGLE_CLIENT_ID")]
    pub google_client_id: Option<String>,
    #[env("GOOGLE_CLIENT_SECRET")]
    pub google_client_secret: Option<String>,
    #[env("GITHUB_CLIENT_ID")]
    pub github_client_id: Option<String>,
    #[env("GITHUB_CLIENT_SECRET")]
    pub github_client_secret: Option<String>,
}

impl SocialLogin {
    /// The configured providers, as they appear in `/auth/{provider}/redirect`.
    pub fn providers(&self) -> Vec<&'static str> {
        [
            ("google", &self.google_client_id, &self.google_client_secret),
            ("github", &self.github_client_id, &self.github_client_secret),
        ]
        .into_iter()
        .filter(|(_, id, secret)| is_set(id) && is_set(secret))
        .map(|(name, _, _)| name)
        .collect()
    }
}

fn is_set(value: &Option<String>) -> bool {
    value.as_deref().is_some_and(|value| !value.is_empty())
}
