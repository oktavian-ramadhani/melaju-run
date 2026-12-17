use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Event, User};

#[model]
pub struct Tenant {
    pub id: i64,
    pub owner_user_id: i64,
    pub name: String,
    pub slug: String,
    pub contact_email: String,
    pub contact_phone: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "owner_user_id")]
    pub owner: BelongsTo<User>,
    #[has_many]
    pub events: HasMany<Event>,
}
