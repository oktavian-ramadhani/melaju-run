use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct MapConfig {
    #[env("OSM_TILE_URL", default = "https://tile.openstreetmap.org/{z}/{x}/{y}.png")]
    pub osm_tile_url: String,
    #[env("OSM_TILE_ATTRIBUTION", default = "© OpenStreetMap contributors")]
    pub osm_tile_attribution: String,
}
