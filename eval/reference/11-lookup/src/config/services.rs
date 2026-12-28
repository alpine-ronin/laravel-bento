use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Rates {
    #[env("RATES_URL", default = "http://127.0.0.1:9900")]
    pub url: String,
}
