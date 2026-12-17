use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

#[model]
pub struct SavedEvent {
    pub id: i64,
    pub user_id: i64,
    pub event_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct EventReminder {
    pub id: i64,
    pub user_id: i64,
    pub event_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, laravel::db::FromRow)]
pub struct ParticipantNotification {
    pub id: i64,
    pub user_id: i64,
    pub event_id: Option<i64>,
    pub source_label: String,
    pub title: String,
    pub body: String,
    pub target_url: String,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
