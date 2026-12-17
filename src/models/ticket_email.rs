use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct TicketEmail {
    pub id: i64,
    pub registration_id: i64,
    pub recipient_email: String,
    pub kind: String,
    pub subject: String,
    pub body_html: String,
    pub body_text: String,
    #[default]
    pub status: String,
    #[default]
    pub attempts: i32,
    pub last_error: Option<String>,
    pub sent_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
