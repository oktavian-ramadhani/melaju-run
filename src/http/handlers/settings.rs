use crate::http::middleware::handle_inertia_requests::{GUEST_PREFS_SESSION_KEY, GuestUiPrefs};
use crate::models::{Registration, User};
use laravel::auth::{Auth, Authenticated};
use laravel::db;
use laravel::hash::{self, Password};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsStateView {
    email: String,
    email_verified: bool,
    city: Option<String>,
    distances: Vec<String>,
    terrain: String,
    pref_reduce_motion: bool,
    pref_reduce_transparency: bool,
    notif_event_updates: bool,
    notif_reminders: bool,
    notif_rpc: bool,
    notif_results: bool,
    notif_promo: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateSettingsInput {
    #[serde(default)]
    pub pref_reduce_motion: bool,
    #[serde(default)]
    pub pref_reduce_transparency: bool,
    #[serde(default)]
    pub notif_event_updates: bool,
    #[serde(default)]
    pub notif_reminders: bool,
    #[serde(default)]
    pub notif_rpc: bool,
    #[serde(default)]
    pub notif_results: bool,
    #[serde(default)]
    pub notif_promo: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct GuestDisplayInput {
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default)]
    pub reduce_transparency: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdatePasswordInput {
    #[validate(required)]
    pub current_password: Password,
    #[validate(required, min_length(8))]
    pub new_password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct DeleteAccountInput {
    #[validate(required)]
    pub current_password: Password,
    #[validate(accepted)]
    pub confirm_delete: bool,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let settings = SettingsStateView {
        email: user.email.clone(),
        email_verified: user.email_verified_at.is_some(),
        city: user.city.clone(),
        distances: user.parsed_distances(),
        terrain: user.terrain_preference.clone(),
        pref_reduce_motion: user.pref_reduce_motion,
        pref_reduce_transparency: user.pref_reduce_transparency,
        notif_event_updates: user.notif_event_updates,
        notif_reminders: user.notif_reminders,
        notif_rpc: user.notif_rpc,
        notif_results: user.notif_results,
        notif_promo: user.notif_promo,
    };

    Ok(inertia::render(
        "Settings",
        props! {
            settings => settings,
        },
    ))
}

pub async fn update_settings(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateSettingsInput>,
) -> laravel::Result<Redirect> {
    update!(user {
        pref_reduce_motion: form.pref_reduce_motion,
        pref_reduce_transparency: form.pref_reduce_transparency,
        notif_event_updates: form.notif_event_updates,
        notif_reminders: form.notif_reminders,
        notif_rpc: form.notif_rpc,
        notif_results: form.notif_results,
        notif_promo: form.notif_promo,
    })
    .await?;

    Ok(Redirect::back().with("status", "Pengaturan berhasil disimpan."))
}

pub async fn update_guest_display(
    session: Session,
    Valid(form): Valid<GuestDisplayInput>,
) -> laravel::Result<Redirect> {
    let mut gp: GuestUiPrefs = session.get(GUEST_PREFS_SESSION_KEY).unwrap_or_default();
    gp.reduce_motion = form.reduce_motion;
    gp.reduce_transparency = form.reduce_transparency;
    session.put(GUEST_PREFS_SESSION_KEY, gp);
    Ok(Redirect::back().with("status", "Preferensi tampilan diperbarui."))
}

pub async fn update_password(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdatePasswordInput>,
) -> laravel::Result<Redirect> {
    if !hash::check(&form.current_password, &user.password).await {
        return Ok(Redirect::back().with("error", "Kata sandi saat ini tidak sesuai."));
    }

    update!(user {
        password: &form.new_password,
    })
    .await?;

    Ok(Redirect::back().with("status", "Kata sandi akun berhasil diperbarui."))
}

pub async fn delete_form(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let active_ticket_count = Registration::query()
        .filter(Registration::user_id.eq(user.id) & Registration::status.eq("confirmed"))
        .count()
        .await?;

    Ok(inertia::render(
        "DeleteAccount",
        props! {
            activeTicketCount => active_ticket_count,
            email => user.email,
        },
    ))
}

pub async fn destroy_account(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    Valid(form): Valid<DeleteAccountInput>,
) -> laravel::Result<Redirect> {
    if !hash::check(&form.current_password, &user.password).await {
        return Ok(Redirect::back().with("error", "Kata sandi tidak sesuai. Akun tidak dihapus."));
    }

    let user_id = user.id;
    let now = laravel::now().timestamp();

    // Preserve confirmed registrations as email-backed guest tickets before removing account
    db::transaction(async |tx| {
        db::query!(
            tx,
            "UPDATE registrations
             SET user_id = NULL, updated_at = {now}
             WHERE user_id = {user_id}"
        )
        .update()
        .await?;

        db::query!(tx, "DELETE FROM users WHERE id = {user_id}")
            .delete()
            .await?;

        Ok(())
    })
    .await?;

    auth.logout().await?;

    Ok(Redirect::to("/welcome").with(
        "status",
        "Akun kamu telah dihapus. Tiket aktif yang sudah terbit tetap dapat diakses melalui email tiket.",
    ))
}
