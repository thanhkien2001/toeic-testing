use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct SeoAnalytics {
    #[env("GA4_MEASUREMENT_ID")]
    pub ga4_measurement_id: Option<String>,

    #[env("GOOGLE_SITE_VERIFICATION")]
    pub google_site_verification: Option<String>,

    #[env("BING_SITE_VERIFICATION")]
    pub bing_site_verification: Option<String>,

    #[env("CLARITY_PROJECT_ID")]
    pub clarity_project_id: Option<String>,
}

impl SeoAnalytics {
    pub fn ga4_id(&self) -> Option<&str> {
        self.ga4_measurement_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn google_verification(&self) -> Option<&str> {
        self.google_site_verification
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn bing_verification(&self) -> Option<&str> {
        self.bing_site_verification
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn clarity_id(&self) -> Option<&str> {
        self.clarity_project_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }
}
