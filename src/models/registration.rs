use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Event, EventCategory, User};

#[model]
pub struct Registration {
    pub id: i64,
    pub event_id: i64,
    pub category_id: i64,
    pub user_id: Option<i64>,
    pub ticket_email: Option<String>,
    pub guest_view_token_hash: Option<String>,
    pub guest_view_token_encrypted: Option<String>,
    pub participant_display_name: String,
    pub bib_display_name: Option<String>,
    pub participant_phone: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_phone: Option<String>,
    pub bib_number: Option<String>,
    pub jersey_size: Option<String>,
    #[default]
    pub status: String,
    #[default]
    pub payment_status: String,
    #[default]
    pub subtotal_idr: i32,
    #[default]
    pub fee_idr: i32,
    #[default]
    pub discount_idr: i32,
    #[default]
    pub total_idr: i32,
    pub payment_reference: Option<String>,
    pub payment_proof_path: Option<String>,
    pub payment_proof_uploaded_at: Option<Timestamp>,
    pub payment_expires_at: Option<Timestamp>,
    pub payment_reviewed_at: Option<Timestamp>,
    pub payment_reviewed_by: Option<i64>,
    pub payment_rejection_reason: Option<String>,
    pub idempotency_key: Option<String>,
    pub consent_accepted_at: Option<Timestamp>,
    pub waiver_version: Option<String>,
    pub waiver_accepted_at: Option<Timestamp>,
    pub claimed_at: Option<Timestamp>,
    pub confirmed_at: Option<Timestamp>,
    #[default]
    pub rpc_status: String,
    pub rpc_picked_up_at: Option<Timestamp>,
    pub rpc_token: Option<String>,
    pub rpc_token_expires_at: Option<Timestamp>,
    #[default]
    pub attendance_status: String,
    pub checked_in_at: Option<Timestamp>,
    #[default]
    pub finish_status: String,
    pub official_time_seconds: Option<i32>,
    pub result_published_at: Option<Timestamp>,
    pub medal_label: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub event: BelongsTo<Event>,
    #[belongs_to(foreign_key = "category_id")]
    pub category: BelongsTo<EventCategory>,
}

pub struct RegistrationPolicy;

#[policy]
impl RegistrationPolicy {
    pub fn view(user: &User, registration: &Registration) -> bool {
        registration.user_id == Some(user.id)
    }

    pub fn show(user: &User, registration: &Registration) -> bool {
        registration.user_id == Some(user.id)
    }

    pub fn refresh_token(user: &User, registration: &Registration) -> bool {
        registration.user_id == Some(user.id)
    }
}
