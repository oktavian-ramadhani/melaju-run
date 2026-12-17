use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct PhotosConfig {
    #[env("PHOTOS_ENABLED", default = false)]
    pub enabled: bool,
    #[env("PHOTOS_FACE_MODE", default = "off")]
    pub face_mode: String,
    #[env("PHOTOS_BIB_MODE", default = "off")]
    pub bib_mode: String,
    #[env("PHOTOS_ALLOW_BROWSE", default = false)]
    pub allow_browse: bool,
    #[env("PHOTOS_ALLOW_DOWNLOAD", default = true)]
    pub allow_download: bool,
    #[env("PHOTOS_EVENT_SCOPE", default = "demo-solo-5k,demo-kota-10k")]
    pub event_scope: String,
    #[env("PHOTOS_MAX_QUERY_BYTES", default = 5242880)]
    pub max_query_bytes: u64,
    #[env("PHOTOS_PAGE_SIZE", default = 24)]
    pub page_size: u32,
    #[env("PHOTOS_RETENTION_DAYS", default = 30)]
    pub retention_days: u32,
    #[env("PHOTOS_FACE_MODEL_VERSION", default = "sim-v1")]
    pub face_model_version: String,
    #[env("PHOTOS_FACE_THRESHOLD", default = 0.38)]
    pub face_threshold: f64,
}

impl PhotosConfig {
    pub fn normalized_mode(raw: &str) -> &'static str {
        match raw.trim().to_ascii_lowercase().as_str() {
            "mock" => "mock",
            "live" => "live",
            _ => "off",
        }
    }

    pub fn effective_face_mode(&self) -> &'static str {
        if !self.enabled {
            return "off";
        }
        Self::normalized_mode(&self.face_mode)
    }

    pub fn effective_bib_mode(&self) -> &'static str {
        if !self.enabled {
            return "off";
        }
        Self::normalized_mode(&self.bib_mode)
    }

    pub fn is_event_allowed(&self, event_slug: &str) -> bool {
        if !self.enabled {
            return false;
        }
        let target = event_slug.trim();
        if target.is_empty() {
            return false;
        }
        self.event_scope
            .split(',')
            .map(str::trim)
            .any(|entry| entry == "*" || entry == target)
    }

    pub fn is_simulation_active(&self) -> bool {
        self.enabled
            && (self.effective_face_mode() == "mock" || self.effective_bib_mode() == "mock")
    }
}
