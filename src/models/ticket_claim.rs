use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

#[model]
pub struct TicketClaimToken {
    pub id: i64,
    pub registration_id: i64,
    pub target_email: String,
    pub token_hash: String,
    pub expires_at: Timestamp,
    pub used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, laravel::db::FromRow)]
pub struct TicketClaimAudit {
    pub id: i64,
    pub registration_id: i64,
    pub actor_user_id: Option<i64>,
    pub action: String,
    pub detail: String,
    pub created_at: Timestamp,
}
