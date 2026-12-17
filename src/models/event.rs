use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{EventCategory, Registration, Tenant};

#[model]
pub struct Event {
    pub id: i64,
    pub tenant_id: i64,
    pub slug: String,
    pub name: String,
    pub city: String,
    pub venue: String,
    pub meeting_point: String,
    #[default]
    pub timezone: String,
    #[default]
    pub status: String,
    #[default]
    pub is_featured: bool,
    pub summary: String,
    #[default]
    pub cover_variant: String,
    pub accent_color: Option<String>,
    #[default]
    pub terrain: String,
    pub atmosphere_color: Option<String>,
    pub cover_image_url: Option<String>,
    #[default]
    pub waiver_version: String,
    #[default]
    pub waiver_text: String,
    #[default]
    pub facilities_json: String,
    #[default]
    pub requirements_text: String,
    #[default]
    pub cancellation_policy: String,
    #[default]
    pub faq_json: String,
    pub organizer_announcement: Option<String>,
    pub organizer_announcement_at: Option<Timestamp>,
    pub registration_opens_at: Timestamp,
    pub registration_closes_at: Timestamp,
    pub rpc_location: String,
    pub rpc_schedule_label: String,
    #[default]
    pub rpc_address: String,
    pub rpc_lat: Option<f64>,
    pub rpc_lng: Option<f64>,
    pub main_session_starts_at: Timestamp,
    pub closed_at: Option<Timestamp>,
    pub gallery_opens_at: Option<Timestamp>,
    pub route_summary: String,
    pub route_revision_label: String,
    #[default]
    pub route_published: bool,
    pub route_geojson: Option<String>,
    #[default]
    pub qris_recipient_name: String,
    #[default]
    pub qris_payload: String,
    #[default]
    pub is_demo_data: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
    #[has_many]
    pub categories: HasMany<EventCategory>,
    #[has_many]
    pub registrations: HasMany<Registration>,
}

impl Event {
    pub fn registration_state(&self, now: Timestamp) -> &'static str {
        if let Some(closed) = self.closed_at
            && now >= closed
        {
            return "closed";
        }
        if now < self.registration_opens_at {
            return "upcoming";
        }
        if now > self.registration_closes_at {
            return "closed";
        }
        "open"
    }
}
