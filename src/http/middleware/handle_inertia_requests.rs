use laravel::db;
use laravel::http::Request;
use laravel::inertia::{Middleware, Props, props};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::config::demo::DemoConfig;
use crate::config::map::MapConfig;
use crate::config::photos::PhotosConfig;
use crate::http::handlers::ticket_claims::CLAIM_SESSION_KEY;
use crate::models::User;

pub const GUEST_PREFS_SESSION_KEY: &str = "melaju_guest_prefs";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuestUiPrefs {
    pub city: Option<String>,
    pub distances: Vec<String>,
    pub terrain: String,
    pub reduce_motion: bool,
    pub reduce_transparency: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SharedUser {
    id: i64,
    name: String,
    display_name: String,
    initials: String,
    avatar_url: Option<String>,
    email: String,
    role: String,
    city: Option<String>,
    phone: Option<String>,
    running_type: Option<String>,
    runner_bio: Option<String>,
    distance_preferences: Vec<String>,
    terrain_preference: String,
    pref_reduce_motion: bool,
    pref_reduce_transparency: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SharedMapConfig {
    osm_tile_url: String,
    osm_tile_attribution: String,
}

pub struct HandleInertiaRequests;

impl Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user_model = request.user::<User>().await?;
        let session = request.session()?;
        let guest_prefs: GuestUiPrefs = session
            .get::<GuestUiPrefs>(GUEST_PREFS_SESSION_KEY)
            .unwrap_or_else(|| GuestUiPrefs {
                city: None,
                distances: Vec::new(),
                terrain: "both".to_owned(),
                reduce_motion: false,
                reduce_transparency: false,
            });

        let unread_count = if let Some(ref u) = user_model {
            db::query!(
                "SELECT COUNT(*) FROM participant_notifications
                 WHERE user_id = {u.id} AND read_at IS NULL"
            )
            .scalar::<i64>()
            .await
            .unwrap_or(Some(0))
            .unwrap_or(0)
        } else {
            0
        };

        let ui_prefs = if let Some(ref u) = user_model {
            GuestUiPrefs {
                city: u.city.clone(),
                distances: u.parsed_distances(),
                terrain: u.terrain_preference.clone(),
                reduce_motion: u.pref_reduce_motion,
                reduce_transparency: u.pref_reduce_transparency,
            }
        } else {
            guest_prefs
        };

        let shared_user = user_model.map(|item| SharedUser {
            id: item.id,
            display_name: item.effective_display_name().to_owned(),
            initials: item.initials(),
            avatar_url: item.avatar_url.clone(),
            name: item.name.clone(),
            email: item.email.clone(),
            role: item.role.clone(),
            city: item.city.clone(),
            phone: item.phone.clone(),
            running_type: item.running_type.clone(),
            runner_bio: item.runner_bio.clone(),
            distance_preferences: item.parsed_distances(),
            terrain_preference: item.terrain_preference.clone(),
            pref_reduce_motion: item.pref_reduce_motion,
            pref_reduce_transparency: item.pref_reduce_transparency,
        });

        let flash_status: Option<String> = session.get("status");
        let flash_error: Option<String> = session.get("error");
        let has_pending_claim = session.has(CLAIM_SESSION_KEY);

        let cfg = laravel::config();
        let demo_cfg = cfg.section::<DemoConfig>();
        let map_cfg = cfg.section::<MapConfig>();
        let photos_cfg = cfg.section::<PhotosConfig>();

        Ok(props! {
            appName => "melaju.run",
            demoLoginEnabled => demo_cfg.login_enabled,
            photosEnabled => photos_cfg.enabled,
            mapConfig => SharedMapConfig {
                osm_tile_url: map_cfg.osm_tile_url.clone(),
                osm_tile_attribution: map_cfg.osm_tile_attribution.clone(),
            },
            hasPendingClaim => has_pending_claim,
            unreadNotificationCount => unread_count,
            uiPrefs => ui_prefs,
            auth => json!({ "user": shared_user }),
            flash => json!({ "status": flash_status, "error": flash_error }),
        })
    }
}
