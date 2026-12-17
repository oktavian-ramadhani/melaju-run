use crate::actions::tickets::record_claim_audit_tx;
use crate::http::handlers::presenters::present_ticket_card;
use crate::http::handlers::tickets;
use crate::models::{Event, EventCategory, Registration, Tenant, TicketClaimToken, User};
use crate::support::tokens::{mask_email, sha256_hex};
use laravel::auth::{Auth, Authenticated};
use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub const CLAIM_SESSION_KEY: &str = "melaju_claim_session";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaimSessionData {
    pub claim_token_hash: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClaimTicketPreview {
    event_name: String,
    event_slug: String,
    category_name: String,
    bib_number: Option<String>,
    participant_display_name: String,
    masked_target_email: String,
}

#[derive(Debug, db::FromRow)]
struct LockedClaimToken {
    id: i64,
    registration_id: i64,
    target_email: String,
    expires_at: Timestamp,
    used_at: Option<Timestamp>,
    revoked_at: Option<Timestamp>,
}

#[derive(Debug, db::FromRow)]
struct LockedClaimRegistration {
    id: i64,
    event_id: i64,
    user_id: Option<i64>,
}

#[laravel::query]
pub struct ClaimQuery {
    #[serde(default)]
    pub token: Option<String>,
}

pub async fn show(
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Response> {
    let query: ClaimQuery = request.query().await.unwrap_or(ClaimQuery { token: None });
    if let Some(raw_token) = query.token.as_deref()
        && !raw_token.trim().is_empty()
    {
        let token_hash = sha256_hex(raw_token.trim());
        session.put(CLAIM_SESSION_KEY, ClaimSessionData { claim_token_hash: token_hash });
        return Ok(redirect!(show).into_response());
    }

    let current_user = auth.user().await?;
    let claim_session: Option<ClaimSessionData> = session.get(CLAIM_SESSION_KEY);
    let current_email = current_user.as_ref().map(|u| u.email.clone());

    let Some(pending) = claim_session else {
        return Ok(inertia::render(
            "TicketClaim",
            props! {
                claimState => "missing",
                preview => Option::<ClaimTicketPreview>::None,
                currentUserEmail => current_email,
                guestTicketPath => Option::<String>::None,
            },
        )
        .into_response());
    };

    let Some(claim_token) =
        TicketClaimToken::first_where(TicketClaimToken::token_hash.eq(pending.claim_token_hash.as_str()))
            .await?
    else {
        return Ok(inertia::render(
            "TicketClaim",
            props! {
                claimState => "invalid",
                preview => Option::<ClaimTicketPreview>::None,
                currentUserEmail => current_email,
                guestTicketPath => Option::<String>::None,
            },
        )
        .into_response());
    };

    let reg = Registration::find_or_fail(claim_token.registration_id).await?;
    let event = Event::find_or_fail(reg.event_id).await?;
    let category = EventCategory::find_or_fail(reg.category_id).await?;
    let organizer_name = Tenant::find(event.tenant_id)
        .await?
        .map(|t| t.name)
        .unwrap_or_else(|| "Penyelenggara".to_owned());

    let card = present_ticket_card(&reg, &event, &organizer_name, &category, None);
    let preview = ClaimTicketPreview {
        event_name: event.name.clone(),
        event_slug: event.slug.clone(),
        category_name: category.name.clone(),
        bib_number: reg.bib_number.clone(),
        participant_display_name: reg.participant_display_name.clone(),
        masked_target_email: mask_email(&claim_token.target_email),
    };

    let now = laravel::now().timestamp();
    let claim_state = if let Some(owner_id) = reg.user_id {
        if current_user.as_ref().is_some_and(|u| u.id == owner_id) {
            "already_claimed_self"
        } else {
            "already_claimed_other"
        }
    } else if claim_token.used_at.is_some() {
        "used"
    } else if claim_token.revoked_at.is_some() || claim_token.expires_at <= now {
        "expired"
    } else if let Some(ref user) = current_user {
        if !user.email.eq_ignore_ascii_case(&claim_token.target_email) {
            "wrong_account"
        } else {
            let duplicate = Registration::first_where(
                Registration::event_id.eq(reg.event_id) & Registration::user_id.eq(user.id),
            )
            .await?;
            if duplicate.is_some() {
                "event_duplicate_user"
            } else {
                "ready_to_confirm"
            }
        }
    } else {
        "needs_auth"
    };

    let safe_guest_path = if claim_state == "already_claimed_other" {
        None
    } else {
        card.guest_ticket_path
    };

    Ok(inertia::render(
        "TicketClaim",
        props! {
            claimState => claim_state,
            preview => Some(preview),
            currentUserEmail => current_email,
            guestTicketPath => safe_guest_path,
        },
    )
    .into_response())
}

pub async fn confirm(
    Authenticated(user): Authenticated<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Response> {
    let wants_json = request.wants_json() && request.header("x-inertia").is_none();
    let Some(pending) = session.get::<ClaimSessionData>(CLAIM_SESSION_KEY) else {
        return conflict_or_redirect(
            wants_json,
            "Sesi klaim tiket tidak ditemukan atau sudah berakhir.",
        );
    };

    enum ClaimTxOutcome {
        Claimed,
        MissingOrExpired(String),
        ConflictOtherOwner(String),
        WrongAccount(String),
        EventDuplicate(String),
    }

    let outcome = db::transaction(async |tx| {
        let now = laravel::now().timestamp();

        let claim_token = db::query!(
            tx,
            "SELECT id, registration_id, target_email, expires_at, used_at, revoked_at
             FROM ticket_claim_tokens
             WHERE token_hash = {pending.claim_token_hash}
             FOR UPDATE"
        )
        .select_one_as::<LockedClaimToken>()
        .await?;

        let Some(claim_token) = claim_token else {
            return Ok(ClaimTxOutcome::MissingOrExpired(
                "Tautan klaim tidak dikenali.".to_owned(),
            ));
        };

        let reg = db::query!(
            tx,
            "SELECT id, event_id, user_id
             FROM registrations
             WHERE id = {claim_token.registration_id}
             FOR UPDATE"
        )
        .select_one_as::<LockedClaimRegistration>()
        .await?;

        let Some(reg) = reg else {
            return Ok(ClaimTxOutcome::MissingOrExpired(
                "Tiket tidak ditemukan.".to_owned(),
            ));
        };

        if let Some(owner_id) = reg.user_id {
            if owner_id == user.id {
                return Ok(ClaimTxOutcome::Claimed);
            }
            return Ok(ClaimTxOutcome::ConflictOtherOwner(
                "Tiket ini sudah terhubung dengan akun lain.".to_owned(),
            ));
        }

        if claim_token.used_at.is_some()
            || claim_token.revoked_at.is_some()
            || claim_token.expires_at <= now
        {
            return Ok(ClaimTxOutcome::MissingOrExpired(
                "Tautan klaim sudah kedaluwarsa atau diganti tautan baru.".to_owned(),
            ));
        }

        if !user.email.eq_ignore_ascii_case(&claim_token.target_email) {
            return Ok(ClaimTxOutcome::WrongAccount(
                "Email akun yang masuk tidak cocok dengan email pemilik tiket ini.".to_owned(),
            ));
        }

        let dup_row = db::query!(
            tx,
            "SELECT id FROM registrations
             WHERE event_id = {reg.event_id} AND user_id = {user.id}
             LIMIT 1"
        )
        .scalar::<i64>()
        .await?;

        if dup_row.is_some() {
            return Ok(ClaimTxOutcome::EventDuplicate(
                "Akun ini sudah memiliki tiket terhubung untuk acara yang sama.".to_owned(),
            ));
        }

        db::query!(
            tx,
            "UPDATE registrations
             SET user_id = {user.id}, claimed_at = {now}, updated_at = {now}
             WHERE id = {reg.id}"
        )
        .update()
        .await?;

        db::query!(
            tx,
            "UPDATE ticket_claim_tokens
             SET used_at = {now}, updated_at = {now}
             WHERE id = {claim_token.id}"
        )
        .update()
        .await?;

        record_claim_audit_tx(
            tx,
            reg.id,
            Some(user.id),
            "ticket_claimed",
            "Peserta menghubungkan tiket tamu ke akun melaju.run.",
            now,
        )
        .await?;

        Ok(ClaimTxOutcome::Claimed)
    })
    .await?;

    match outcome {
        ClaimTxOutcome::Claimed => {
            session.forget(CLAIM_SESSION_KEY);
            if wants_json {
                return Ok(Json(json!({ "claimed": true })).into_response());
            }
            Ok(redirect!(tickets::index)
                .with("status", "Tiket berhasil dihubungkan dengan akun kamu.")
                .into_response())
        }
        ClaimTxOutcome::ConflictOtherOwner(msg) | ClaimTxOutcome::EventDuplicate(msg) => {
            conflict_or_redirect(wants_json, &msg)
        }
        ClaimTxOutcome::MissingOrExpired(msg) | ClaimTxOutcome::WrongAccount(msg) => {
            if wants_json {
                return Ok(Json(json!({ "message": msg }))
                    .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                    .into_response());
            }
            Ok(redirect!(show).with("error", msg).into_response())
        }
    }
}

pub async fn switch_account(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let saved_claim: Option<ClaimSessionData> = session.get(CLAIM_SESSION_KEY);
    auth.logout().await?;
    if let Some(claim) = saved_claim {
        session.put(CLAIM_SESSION_KEY, claim);
    }
    Ok(redirect!(show).with(
        "status",
        "Silakan masuk dengan akun yang memakai email tiket atau buat akun baru.",
    ))
}

fn conflict_or_redirect(wants_json: bool, msg: &str) -> laravel::Result<Response> {
    if wants_json {
        return Ok(Json(json!({ "message": msg }))
            .with_status(StatusCode::CONFLICT)
            .into_response());
    }
    Ok(redirect!(show).with("error", msg).into_response())
}
