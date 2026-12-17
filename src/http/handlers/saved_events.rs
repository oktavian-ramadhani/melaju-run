use crate::http::handlers::presenters::safe_internal_path;
use crate::models::{Event, EventReminder, SavedEvent, User};
use laravel::auth::Auth;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
pub struct ToggleRedirectInput {
    #[serde(default)]
    pub next: Option<String>,
}

pub async fn toggle_saved(
    Params(event_id): Params<i64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Response> {
    let wants_json = request.wants_json() && request.header("x-inertia").is_none();
    let Some(user) = auth.user().await? else {
        if wants_json {
            return Ok(Json(json!({ "message": "Masuk untuk menyimpan event." }))
                .with_status(StatusCode::UNAUTHORIZED)
                .into_response());
        }
        let next_url = request
            .header("referer")
            .and_then(|r| {
                r.find("://")
                    .and_then(|i| r[i + 3..].find('/').map(|p| &r[i + 3 + p..]))
            })
            .unwrap_or("/jelajah");
        let safe_next = safe_internal_path(Some(next_url), "/jelajah");
        return Ok(Redirect::to(format!(
            "/masuk?next={}",
            url_encode_simple(&safe_next)
        ))
        .with("status", "Masuk dulu untuk menyimpan event ke daftar simpananmu.")
        .into_response());
    };

    let _event = Event::first_where(Event::id.eq(event_id) & Event::status.eq("published"))
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let saved = if let Some(existing) = SavedEvent::first_where(
        SavedEvent::user_id.eq(user.id) & SavedEvent::event_id.eq(event_id),
    )
    .await?
    {
        existing.delete().await?;
        false
    } else {
        create!(SavedEvent {
            user_id: user.id,
            event_id,
        })
        .await?;
        true
    };

    if wants_json {
        return Ok(Json(json!({ "saved": saved })).into_response());
    }

    let msg = if saved {
        "Event disimpan ke daftar simpanan."
    } else {
        "Event dihapus dari simpanan."
    };
    Ok(Redirect::back().with("status", msg).into_response())
}

pub async fn toggle_reminder(
    Params(event_id): Params<i64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Response> {
    let wants_json = request.wants_json() && request.header("x-inertia").is_none();
    let Some(user) = auth.user().await? else {
        if wants_json {
            return Ok(Json(json!({ "message": "Masuk untuk menyalakan pengingat." }))
                .with_status(StatusCode::UNAUTHORIZED)
                .into_response());
        }
        return Ok(Redirect::to("/masuk")
            .with("status", "Masuk dulu untuk menyalakan pengingat event.")
            .into_response());
    };

    let _event = Event::first_where(Event::id.eq(event_id) & Event::status.eq("published"))
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let reminded = if let Some(existing) = EventReminder::first_where(
        EventReminder::user_id.eq(user.id) & EventReminder::event_id.eq(event_id),
    )
    .await?
    {
        existing.delete().await?;
        false
    } else {
        create!(EventReminder {
            user_id: user.id,
            event_id,
        })
        .await?;
        true
    };

    if wants_json {
        return Ok(Json(json!({ "reminded": reminded })).into_response());
    }

    let msg = if reminded {
        "Pengingat jadwal acara dinyalakan."
    } else {
        "Pengingat jadwal acara dimatikan."
    };
    Ok(Redirect::back().with("status", msg).into_response())
}

fn url_encode_simple(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for byte in raw.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(byte as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    out
}
