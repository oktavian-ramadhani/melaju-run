use crate::actions::tickets::expire_stale_qris_reservations;
use crate::http::handlers::guest_tickets;
use crate::models::Registration;
use crate::support::tokens::sha256_hex;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct UploadProof {
    #[validate(
        required,
        extensions("jpg", "jpeg", "png", "webp", "pdf"),
        max_kilobytes(5120)
    )]
    pub proof_image: UploadedFile,
}

pub async fn store(
    Params(token): Params<String>,
    Valid(form): Valid<UploadProof>,
) -> laravel::Result<Redirect> {
    expire_stale_qris_reservations().await?;

    let token_hash = sha256_hex(token.trim());
    let reg = Registration::first_where(Registration::guest_view_token_hash.eq(token_hash.as_str()))
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if reg.payment_status != "pending_payment" && reg.payment_status != "rejected" {
        return Ok(redirect!(guest_tickets::show, token)
            .with("error", "Status tiket ini tidak lagi menerima unggahan bukti pembayaran."));
    }

    let stored_path = form.proof_image.store("proofs").await?;
    let now = laravel::now().timestamp();

    db::query!(
        "UPDATE registrations
         SET status = 'proof_in_review',
             payment_status = 'proof_in_review',
             payment_proof_path = {stored_path},
             payment_proof_uploaded_at = {now},
             payment_rejection_reason = NULL,
             updated_at = {now}
         WHERE id = {reg.id}"
    )
    .update()
    .await?;

    Ok(redirect!(guest_tickets::show, token).with(
        "status",
        "Bukti pembayaran diterima. Panitia akan memverifikasi pembayaran kamu.",
    ))
}
