use crate::http::handlers::presenters::present_notification;
use crate::models::{ParticipantNotification, User};
use laravel::auth::{Auth, Authenticated};
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let Some(user) = auth.user().await? else {
        return Ok(inertia::render(
            "Notifications",
            props! {
                isGuest => true,
                today => Vec::<crate::http::handlers::presenters::NotificationItemView>::new(),
                earlier => Vec::<crate::http::handlers::presenters::NotificationItemView>::new(),
            },
        ));
    };

    let rows = db::query!(
        "SELECT id, user_id, event_id, source_label, title, body, target_url, read_at, created_at
         FROM participant_notifications
         WHERE user_id = {user.id}
         ORDER BY created_at DESC
         LIMIT 50"
    )
    .select_as::<ParticipantNotification>()
    .await?;

    let now = laravel::now().timestamp();
    let mut today = Vec::new();
    let mut earlier = Vec::new();

    for row in &rows {
        let item = present_notification(row, now);
        if item.is_today {
            today.push(item);
        } else {
            earlier.push(item);
        }
    }

    Ok(inertia::render(
        "Notifications",
        props! {
            isGuest => false,
            today => today,
            earlier => earlier,
        },
    ))
}

pub async fn mark_read(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let now = laravel::now().timestamp();
    db::query!(
        "UPDATE participant_notifications
         SET read_at = {now}
         WHERE user_id = {user.id} AND read_at IS NULL"
    )
    .update()
    .await?;

    Ok(Redirect::back().with("status", "Semua kabar ditandai sudah dibaca."))
}
