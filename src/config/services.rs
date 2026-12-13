use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Client IDs of the social login providers. A provider without one is not offered on the login
/// and register pages (its routes return 404).
#[derive(Debug, Clone, Section)]
pub struct SocialLogin {
    #[env("GOOGLE_CLIENT_ID")]
    pub google_client_id: Option<String>,
    #[env("GITHUB_CLIENT_ID")]
    pub github_client_id: Option<String>,
}

impl SocialLogin {
    /// The configured providers, as they appear in `/auth/{provider}/redirect`.
    pub fn providers(&self) -> Vec<&'static str> {
        [("google", &self.google_client_id), ("github", &self.github_client_id)]
            .into_iter()
            .filter(|(_, id)| id.as_deref().is_some_and(|id| !id.is_empty()))
            .map(|(name, _)| name)
            .collect()
    }
}
