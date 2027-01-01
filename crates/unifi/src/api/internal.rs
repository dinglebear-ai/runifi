#[derive(Debug, Clone)]
pub struct InternalNetworkApi {
    base_url: String,
    site: String,
    legacy: bool,
}

impl InternalNetworkApi {
    pub fn new(base_url: impl Into<String>, site: impl Into<String>, legacy: bool) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            site: site.into(),
            legacy,
        }
    }

    pub fn new_for_test(
        base_url: impl Into<String>,
        site: impl Into<String>,
        legacy: bool,
    ) -> Self {
        Self::new(base_url, site, legacy)
    }

    pub fn v1_site_path(&self, suffix: &str) -> String {
        let suffix = suffix.trim_start_matches('/');
        let prefix = if self.legacy { "" } else { "/proxy/network" };
        format!("{prefix}/api/s/{site}/{suffix}", site = self.site)
    }

    pub fn v2_site_path(&self, suffix: &str) -> String {
        let suffix = suffix.trim_start_matches('/');
        if self.legacy {
            format!("/v2/api/site/{site}/{suffix}", site = self.site)
        } else {
            format!(
                "/proxy/network/v2/api/site/{site}/{suffix}",
                site = self.site
            )
        }
    }

    /// Resolve site-relative v1/v2 routes and controller-wide resources identically in probes and dispatch.
    pub fn resolve(&self, path: &str) -> String {
        if path.starts_with("/api/") || path.starts_with("/v2/api/") || path == "/status" {
            let prefix = if self.legacy { "" } else { "/proxy/network" };
            format!("{prefix}{path}")
        } else if let Some(suffix) = path.strip_prefix("/v2/") {
            self.v2_site_path(suffix.trim_start_matches("api/site/{site}/"))
        } else {
            self.v1_site_path(path)
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}
