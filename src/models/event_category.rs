use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Event, Registration};

#[model]
pub struct EventCategory {
    pub id: i64,
    pub event_id: i64,
    pub code: String,
    pub name: String,
    #[default]
    pub price_idr: i32,
    #[default]
    pub fee_idr: i32,
    #[default]
    pub distance_meters: i32,
    #[default]
    pub cutoff_minutes: i32,
    #[default]
    pub jersey_sizes_json: String,
    pub capacity: i32,
    #[default]
    pub confirmed_count: i32,
    #[default]
    pub active_reserved_count: i32,
    pub flag_off_label: String,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub event: BelongsTo<Event>,
    #[has_many(foreign_key = "category_id")]
    pub registrations: HasMany<Registration>,
}

impl EventCategory {
    pub fn remaining_quota(&self) -> i32 {
        (self.capacity - self.confirmed_count - self.active_reserved_count).max(0)
    }

    pub fn parsed_jersey_sizes(&self) -> Vec<String> {
        serde_json::from_str::<Vec<String>>(&self.jersey_sizes_json)
            .unwrap_or_else(|_| vec!["S".into(), "M".into(), "L".into(), "XL".into()])
    }
}
