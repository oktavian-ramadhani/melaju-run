use crate::mail::TicketConfirmedMail;
use crate::models::{Event, EventCategory, Registration, TicketEmail};
use crate::support::tokens::{generate_token, render_qr_svg, sha256_hex};
use laravel::crypt;
use laravel::db::{self, AnyTransaction};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};

pub async fn next_bib_number_tx(
    tx: &mut AnyTransaction<'_>,
    event_id: i64,
    category_code: &str,
) -> laravel::Result<String> {
    let normalized = category_code.trim().to_uppercase();
    let (start_num, end_num) = match normalized.as_str() {
        "5K" => (5101_i64, 5999_i64),
        "10K" => (1001_i64, 1999_i64),
        "21K" | "HM" => (2101_i64, 2999_i64),
        "42K" | "FM" => (4201_i64, 4999_i64),
        _ => (3001_i64, 3999_i64),
    };

    let current_max = db::query!(
        tx,
        "SELECT COALESCE(MAX(CAST(bib_number AS BIGINT)), 0)
         FROM registrations
         WHERE event_id = {event_id}
           AND bib_number ~ '^[0-9]+$'
           AND CAST(bib_number AS BIGINT) BETWEEN {start_num} AND {end_num}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let next_num = if current_max >= start_num {
        current_max + 1
    } else {
        start_num
    };

    Ok(next_num.to_string())
}

pub fn new_rpc_token(event_slug: &str, bib_number: &str) -> String {
    let prefix = event_slug
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .take(8)
        .collect::<String>()
        .to_uppercase();
    let suffix = laravel::str::random(10).to_uppercase();
    format!("RPC-{prefix}-{bib_number}-{suffix}")
}

pub fn issue_guest_tokens() -> laravel::Result<(String, String, String)> {
    let raw = generate_token();
    let hash = sha256_hex(&raw);
    let encrypted = crypt::encrypt_string(&raw)?;
    Ok((raw, hash, encrypted))
}

pub fn decrypt_guest_token(registration: &Registration) -> Option<String> {
    let encrypted = registration.guest_view_token_encrypted.as_deref()?;
    crypt::decrypt_string(encrypted).ok()
}

pub async fn issue_claim_token_tx(
    tx: &mut AnyTransaction<'_>,
    registration_id: i64,
    target_email: &str,
    now: Timestamp,
    audit_action: &str,
    audit_detail: &str,
) -> laravel::Result<String> {
    let normalized_email = target_email.trim().to_lowercase();

    db::query!(
        tx,
        "UPDATE ticket_claim_tokens
         SET revoked_at = {now}, updated_at = {now}
         WHERE registration_id = {registration_id}
           AND used_at IS NULL
           AND revoked_at IS NULL"
    )
    .update()
    .await?;

    let raw_token = generate_token();
    let token_hash = sha256_hex(&raw_token);
    let expires_at = now.plus(7.days());

    db::query!(
        tx,
        "INSERT INTO ticket_claim_tokens
            (registration_id, target_email, token_hash, expires_at, created_at, updated_at)
         VALUES
            ({registration_id}, {normalized_email}, {token_hash}, {expires_at}, {now}, {now})"
    )
    .insert()
    .await?;

    record_claim_audit_tx(tx, registration_id, None, audit_action, audit_detail, now).await?;

    Ok(raw_token)
}

pub async fn record_claim_audit_tx(
    tx: &mut AnyTransaction<'_>,
    registration_id: i64,
    actor_user_id: Option<i64>,
    action: &str,
    detail: &str,
    now: Timestamp,
) -> laravel::Result<()> {
    db::query!(
        tx,
        "INSERT INTO ticket_claim_audits
            (registration_id, actor_user_id, action, detail, created_at)
         VALUES
            ({registration_id}, {actor_user_id}, {action}, {detail}, {now})"
    )
    .insert()
    .await?;

    Ok(())
}

pub struct ConfirmationEmailInput<'a> {
    pub registration_id: i64,
    pub event: &'a Event,
    pub category: &'a EventCategory,
    pub participant_name: &'a str,
    pub recipient_email: &'a str,
    pub bib_number: &'a str,
    pub rpc_token: &'a str,
    pub guest_url: &'a str,
    pub claim_url: &'a str,
    pub kind: &'a str,
    pub now: Timestamp,
}

pub async fn enqueue_confirmation_email_tx(
    tx: &mut AnyTransaction<'_>,
    input: ConfirmationEmailInput<'_>,
) -> laravel::Result<i64> {
    let qr_svg = render_qr_svg(input.rpc_token);
    let subject = match input.kind {
        "claim_resend" => format!(
            "Tautan klaim tiket {} (BIB {})",
            input.event.name, input.bib_number
        ),
        _ => format!(
            "Tiket {} kamu aktif · BIB {}",
            input.event.name, input.bib_number
        ),
    };

    let e_name = escape_html(&input.event.name);
    let c_name = escape_html(&input.category.name);
    let p_name = escape_html(input.participant_name);
    let bib = escape_html(input.bib_number);
    let rpc_tok = escape_html(input.rpc_token);
    let rpc_loc = escape_html(&input.event.rpc_location);
    let rpc_sched = escape_html(&input.event.rpc_schedule_label);
    let rpc_addr = escape_html(&input.event.rpc_address);
    let venue = escape_html(&input.event.venue);
    let guest_href = escape_html(input.guest_url);
    let claim_href = escape_html(input.claim_url);

    let body_html = format!(
        r#"<div style="font-family:-apple-system,BlinkMacSystemFont,'SF Pro Text',system-ui,sans-serif;background:#F5F6FA;padding:24px;color:#101A42;">
  <div style="max-width:520px;margin:0 auto;background:#FFFFFF;border-radius:16px;border:1px solid #DCE3EE;overflow:hidden;">
    <div style="background:#101A42;color:#FFFFFF;padding:20px 24px;">
      <div style="font-size:12px;letter-spacing:0.06em;text-transform:uppercase;opacity:0.85;">melaju.run · Konfirmasi Tiket</div>
      <h1 style="margin:6px 0 0;font-size:22px;line-height:1.2;color:#FFFFFF;">{e_name}</h1>
      <p style="margin:6px 0 0;font-size:14px;color:#DCE3EE;">Kategori {c_name} · {venue}</p>
    </div>
    <div style="padding:24px;">
      <p style="margin:0 0 12px;font-size:15px;">Halo <strong>{p_name}</strong>, registrasi kamu sudah aktif dan siap digunakan saat pengambilan race pack.</p>
      <div style="background:#F5F6FA;border:1px solid #DCE3EE;border-radius:12px;padding:16px;text-align:center;margin-bottom:16px;">
        <div style="font-size:12px;font-weight:600;color:#47546F;letter-spacing:0.06em;text-transform:uppercase;">Nomor BIB</div>
        <div style="font-size:36px;font-weight:800;font-style:italic;color:#101A42;letter-spacing:0.04em;margin-top:4px;">{bib}</div>
      </div>
      <div style="background:#FFFFFF;border:1px solid #DCE3EE;border-radius:12px;padding:20px;text-align:center;margin-bottom:16px;">
        <div style="display:inline-block;padding:12px;background:#FFFFFF;border-radius:10px;">{qr_svg}</div>
        <div style="margin-top:10px;font-size:14px;font-weight:700;color:#101A42;">QR pengambilan race pack</div>
        <div style="margin-top:4px;font-size:13px;color:#47546F;font-family:monospace;">{rpc_tok}</div>
      </div>
      <div style="background:#F5F6FA;border-radius:12px;padding:14px 16px;font-size:14px;line-height:1.5;margin-bottom:18px;">
        <div><strong>Lokasi race pack:</strong> {rpc_loc}</div>
        <div><strong>Jadwal:</strong> {rpc_sched}</div>
        <div><strong>Alamat:</strong> {rpc_addr}</div>
      </div>
      <p style="margin:0 0 16px;">
        <a href="{guest_href}" style="display:inline-block;background:#1554F5;color:#FFFFFF;text-decoration:none;font-weight:600;font-size:15px;padding:12px 18px;border-radius:10px;">Buka halaman tiket tamu</a>
      </p>
      <hr style="border:none;border-top:1px solid #DCE3EE;margin:24px 0 18px;" />
      <div style="background:#F5F6FA;border-radius:12px;padding:16px;">
        <div style="font-size:12px;font-weight:700;color:#47546F;text-transform:uppercase;letter-spacing:0.05em;">Langkah opsional</div>
        <p style="margin:6px 0 14px;font-size:14px;line-height:1.5;color:#101A42;">Mau akses tiket langsung di tab Tiket dan tetap aman saat ganti perangkat? Hubungkan tiket ini ke akun melaju.run kamu.</p>
        <a href="{claim_href}" style="display:inline-block;background:#101A42;color:#FFFFFF;text-decoration:none;font-weight:600;font-size:14px;padding:11px 16px;border-radius:10px;">Hubungkan tiket ini dengan akun kamu</a>
      </div>
    </div>
  </div>
</div>"#
    );

    let body_text = format!(
        "Konfirmasi Tiket melaju.run\n\
         Event: {0}\n\
         Kategori: {1}\n\
         Peserta: {2}\n\
         Nomor BIB: {3}\n\
         QR pengambilan race pack (Token): {4}\n\
         Lokasi race pack: {5} ({6})\n\
         Alamat: {7}\n\
         Halaman tiket tamu: {8}\n\n\
         [Langkah opsional]\n\
         Hubungkan tiket ini dengan akun kamu: {9}\n",
        input.event.name,
        input.category.name,
        input.participant_name,
        input.bib_number,
        input.rpc_token,
        input.event.rpc_location,
        input.event.rpc_schedule_label,
        input.event.rpc_address,
        input.guest_url,
        input.claim_url
    );

    let reg_id = input.registration_id;
    let recipient = input.recipient_email;
    let kind = input.kind;
    let now = input.now;

    let email_id = db::query!(
        tx,
        "INSERT INTO ticket_emails
            (registration_id, recipient_email, kind, subject, body_html, body_text, status, attempts, created_at, updated_at)
         VALUES
            ({reg_id}, {recipient}, {kind}, {subject}, {body_html}, {body_text}, 'queued', 0, {now}, {now})
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("Failed to insert ticket email outbox row"))?;

    Ok(email_id)
}

#[allow(clippy::too_many_arguments)]
pub async fn enqueue_qris_pending_email_tx(
    tx: &mut AnyTransaction<'_>,
    registration_id: i64,
    event: &Event,
    category: &EventCategory,
    participant_name: &str,
    recipient_email: &str,
    payment_reference: &str,
    guest_url: &str,
    now: Timestamp,
) -> laravel::Result<i64> {
    let subject = format!(
        "Menunggu pembayaran QRIS · {} ({})",
        event.name, category.name
    );
    let e_name = escape_html(&event.name);
    let c_name = escape_html(&category.name);
    let p_name = escape_html(participant_name);
    let ref_code = escape_html(payment_reference);
    let guest_href = escape_html(guest_url);

    let body_html = format!(
        r#"<div style="font-family:-apple-system,BlinkMacSystemFont,'SF Pro Text',system-ui,sans-serif;background:#F5F6FA;padding:24px;color:#101A42;">
  <div style="max-width:520px;margin:0 auto;background:#FFFFFF;border-radius:16px;border:1px solid #DCE3EE;padding:24px;">
    <div style="font-size:12px;font-weight:700;color:#8F4E00;text-transform:uppercase;">Menunggu Pembayaran QRIS</div>
    <h1 style="margin:6px 0 8px;font-size:22px;">{e_name} · {c_name}</h1>
    <p style="margin:0 0 12px;font-size:15px;">Halo <strong>{p_name}</strong>, kuota kategori kamu telah diamankan sementara. Kode pembayaran <strong>{ref_code}</strong>.</p>
    <p style="margin:0 0 18px;font-size:14px;color:#47546F;">Selesaikan pembayaran QRIS lalu unggah bukti bayar pada halaman tiket tamu. Nomor BIB dan QR pengambilan race pack diterbitkan setelah verifikasi panitia.</p>
    <a href="{guest_href}" style="display:inline-block;background:#1554F5;color:#FFFFFF;text-decoration:none;font-weight:600;font-size:15px;padding:12px 18px;border-radius:10px;">Buka halaman pembayaran tiket tamu</a>
  </div>
</div>"#
    );

    let body_text = format!(
        "Reservasi sementara {}\nKategori: {}\nPeserta: {}\nKode referensi: {}\nBuka halaman pembayaran: {}\n",
        event.name, category.name, participant_name, payment_reference, guest_url
    );

    let email_id = db::query!(
        tx,
        "INSERT INTO ticket_emails
            (registration_id, recipient_email, kind, subject, body_html, body_text, status, attempts, created_at, updated_at)
         VALUES
            ({registration_id}, {recipient_email}, 'qris_pending', {subject}, {body_html}, {body_text}, 'queued', 0, {now}, {now})
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("Failed to insert QRIS email outbox row"))?;

    Ok(email_id)
}

pub async fn deliver_outbox_email(email_id: i64) {
    let Ok(Some(record)) = TicketEmail::find(email_id).await else {
        return;
    };

    let now = laravel::now().timestamp();
    let mailable = TicketConfirmedMail {
        subject: record.subject.clone(),
        body_html: record.body_html.clone(),
        body_text: record.body_text.clone(),
    };

    match laravel::mail::to(record.recipient_email.as_str())
        .send(mailable)
        .await
    {
        Ok(_) => {
            let next_attempts = record.attempts + 1;
            let _ = db::query!(
                "UPDATE ticket_emails
                 SET status = 'sent',
                     attempts = {next_attempts},
                     sent_at = {now},
                     last_error = NULL,
                     updated_at = {now}
                 WHERE id = {record.id}"
            )
            .update()
            .await;
        }
        Err(err) => {
            tracing::warn!(email_id = record.id, error = %err, "Failed to deliver ticket outbox email");
            let next_attempts = record.attempts + 1;
            let err_msg = err.to_string();
            let _ = db::query!(
                "UPDATE ticket_emails
                 SET status = 'failed',
                     attempts = {next_attempts},
                     last_error = {err_msg},
                     updated_at = {now}
                 WHERE id = {record.id}"
            )
            .update()
            .await;
        }
    }
}

#[derive(Debug, db::FromRow)]
struct ExpiredReservationRow {
    id: i64,
    category_id: i64,
}

pub async fn expire_stale_qris_reservations() -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let expired_rows = db::query!(
        "SELECT id, category_id
         FROM registrations
         WHERE payment_status = 'pending_payment'
           AND payment_expires_at IS NOT NULL
           AND payment_expires_at < {now}"
    )
    .select_as::<ExpiredReservationRow>()
    .await?;

    if expired_rows.is_empty() {
        return Ok(());
    }

    db::transaction(async |tx| {
        for row in expired_rows {
            let reg_id = row.id;
            let category_id = row.category_id;

            let affected = db::query!(
                tx,
                "UPDATE registrations
                 SET status = 'expired',
                     payment_status = 'expired',
                     updated_at = {now}
                 WHERE id = {reg_id}
                   AND payment_status = 'pending_payment'"
            )
            .update()
            .await?;

            if affected > 0 {
                db::query!(
                    tx,
                    "UPDATE event_categories
                     SET active_reserved_count = GREATEST(0, active_reserved_count - 1),
                         updated_at = {now}
                     WHERE id = {category_id}"
                )
                .update()
                .await?;
            }
        }
        Ok(())
    })
    .await
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
