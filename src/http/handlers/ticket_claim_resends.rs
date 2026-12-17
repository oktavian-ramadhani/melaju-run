use crate::actions::tickets::{
    ConfirmationEmailInput, decrypt_guest_token, deliver_outbox_email,
    enqueue_confirmation_email_tx, issue_claim_token_tx,
};
use crate::http::handlers::guest_tickets;
use crate::http::handlers::ticket_claims::{self, CLAIM_SESSION_KEY, ClaimSessionData};
use crate::models::{Event, EventCategory, Registration, TicketClaimToken};
use crate::support::tokens::sha256_hex;
use laravel::db;
use laravel::prelude::*;

pub async fn store_from_guest(Params(token): Params<String>) -> laravel::Result<Redirect> {
    let token_hash = sha256_hex(token.trim());
    let reg = Registration::first_where(Registration::guest_view_token_hash.eq(token_hash.as_str()))
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let Some(email_id) = issue_resend_for_registration(&reg, Some(token.trim())).await? else {
        return Ok(redirect!(guest_tickets::show, token).with(
            "error",
            "Tiket belum aktif atau sudah terhubung ke akun.",
        ));
    };

    deliver_outbox_email(email_id).await;

    Ok(redirect!(guest_tickets::show, token).with(
        "status",
        "Tautan klaim baru dikirim ke email tanpa mengubah QR pengambilan race pack.",
    ))
}

pub async fn store_from_claim_session(session: Session) -> laravel::Result<Redirect> {
    let Some(pending) = session.get::<ClaimSessionData>(CLAIM_SESSION_KEY) else {
        return Ok(redirect!(ticket_claims::show)
            .with("error", "Sesi klaim tidak ditemukan."));
    };

    let Some(claim_token) =
        TicketClaimToken::first_where(TicketClaimToken::token_hash.eq(pending.claim_token_hash.as_str()))
            .await?
    else {
        return Ok(redirect!(ticket_claims::show)
            .with("error", "Token klaim tidak ditemukan."));
    };

    let reg = Registration::find_or_fail(claim_token.registration_id).await?;

    let Some(email_id) = issue_resend_for_registration(&reg, None).await? else {
        return Ok(redirect!(ticket_claims::show).with(
            "error",
            "Tiket sudah terhubung dengan akun atau belum dikonfirmasi.",
        ));
    };

    deliver_outbox_email(email_id).await;

    Ok(redirect!(ticket_claims::show).with(
        "status",
        "Tautan klaim baru telah dikirim ulang ke kotak masuk email tiket.",
    ))
}

async fn issue_resend_for_registration(
    reg: &Registration,
    explicit_guest_token: Option<&str>,
) -> laravel::Result<Option<i64>> {
    if reg.user_id.is_some() || reg.status != "confirmed" {
        return Ok(None);
    }

    let (Some(recipient), Some(bib), Some(rpc_token)) = (
        reg.ticket_email.as_deref(),
        reg.bib_number.as_deref(),
        reg.rpc_token.as_deref(),
    ) else {
        return Ok(None);
    };

    let event = Event::find_or_fail(reg.event_id).await?;
    let category = EventCategory::find_or_fail(reg.category_id).await?;

    let raw_guest = explicit_guest_token
        .map(str::to_owned)
        .or_else(|| decrypt_guest_token(reg))
        .unwrap_or_default();
    let guest_url = if raw_guest.is_empty() {
        route!(crate::http::handlers::events::show, &event.slug)?
    } else {
        route!(guest_tickets::show, &raw_guest)?
    };

    let claim_base_url = route!(ticket_claims::show)?;
    let now = laravel::now().timestamp();
    let email_id = db::transaction(async |tx| {
        let claim_token = issue_claim_token_tx(
            tx,
            reg.id,
            recipient,
            now,
            "claim_token_resent",
            "Menerbitkan ulang token klaim tanpa mengubah QR RPC.",
        )
        .await?;
        let claim_url = format!("{claim_base_url}?token={claim_token}");

        enqueue_confirmation_email_tx(
            tx,
            ConfirmationEmailInput {
                registration_id: reg.id,
                event: &event,
                category: &category,
                participant_name: &reg.participant_display_name,
                recipient_email: recipient,
                bib_number: bib,
                rpc_token,
                guest_url: &guest_url,
                claim_url: &claim_url,
                kind: "claim_resend",
                now,
            },
        )
        .await
    })
    .await?;

    Ok(Some(email_id))
}
