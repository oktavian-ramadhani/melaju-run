use crate::actions::tickets::{
    ConfirmationEmailInput, deliver_outbox_email, enqueue_confirmation_email_tx,
    expire_stale_qris_reservations, issue_claim_token_tx, new_rpc_token, next_bib_number_tx,
};
use crate::http::handlers::guest_tickets;
use crate::http::handlers::presenters::{ClientOrderView, format_idr, format_wib_timestamp};
use crate::http::handlers::ticket_claims;
use crate::models::{Event, EventCategory, Registration, Tenant, User};
use laravel::auth::Authenticated;
use laravel::crypt;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::time::ToSpan;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClientEventSummary {
    id: i64,
    name: String,
    slug: String,
    city: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct RejectOrder {
    #[validate(max_length(300))]
    pub reason: Option<String>,
}

#[derive(Debug, db::FromRow)]
struct LockedOrderRegistration {
    id: i64,
    category_id: i64,
    ticket_email: Option<String>,
    guest_view_token_encrypted: Option<String>,
    participant_display_name: String,
    bib_number: Option<String>,
    payment_status: String,
}

#[derive(Debug, db::FromRow)]
struct LockedOrderCategory {
    id: i64,
    code: String,
    capacity: i32,
    confirmed_count: i32,
}

async fn authorize_event_owner(event_id: i64, user: &User) -> laravel::Result<Event> {
    let event = Event::find_or_fail(event_id).await?;

    if user.role == "superadmin" {
        return Ok(event);
    }

    let owns = Tenant::first_where(
        Tenant::id.eq(event.tenant_id) & Tenant::owner_user_id.eq(user.id),
    )
    .await?
    .is_some();

    if !owns {
        return Err(laravel::abort(403));
    }

    Ok(event)
}

pub async fn index(
    Params(event_id): Params<i64>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Page> {
    let event = authorize_event_owner(event_id, &user).await?;
    expire_stale_qris_reservations().await?;

    let categories = EventCategory::query()
        .filter(EventCategory::event_id.eq(event.id))
        .get()
        .await?;

    let regs = Registration::query()
        .filter(Registration::event_id.eq(event.id))
        .order_by(Registration::created_at.desc())
        .get()
        .await?;

    let mut orders = Vec::new();
    for reg in &regs {
        if reg.payment_status == "free" && reg.payment_reference.is_none() {
            continue;
        }
        let Some(cat) = categories.iter().find(|c| c.id == reg.category_id) else {
            continue;
        };
        let payment_proof_url = reg
            .payment_proof_path
            .as_ref()
            .map(|_| format!("/client/events/{}/orders/{}/proof", event.id, reg.id));
        orders.push(ClientOrderView {
            id: reg.id,
            event_id: event.id,
            category_code: cat.code.clone(),
            category_name: cat.name.clone(),
            price_label: format_idr(cat.price_idr),
            participant_display_name: reg.participant_display_name.clone(),
            ticket_email: reg.ticket_email.clone(),
            bib_number: reg.bib_number.clone(),
            status: reg.status.clone(),
            payment_status: reg.payment_status.clone(),
            payment_reference: reg.payment_reference.clone(),
            payment_proof_url,
            payment_proof_uploaded_at_label: reg
                .payment_proof_uploaded_at
                .map(format_wib_timestamp),
            payment_rejection_reason: reg.payment_rejection_reason.clone(),
            created_at_label: format_wib_timestamp(reg.created_at),
        });
    }

    let event_summary = ClientEventSummary {
        id: event.id,
        name: event.name,
        slug: event.slug,
        city: event.city,
    };

    Ok(inertia::render(
        "ClientOrders",
        props! {
            event => event_summary,
            orders => orders,
        },
    ))
}

pub async fn proof_file(
    Params((event_id, reg_id)): Params<(i64, i64)>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<FileResponse> {
    let event = authorize_event_owner(event_id, &user).await?;

    let reg = Registration::first_where(
        Registration::id.eq(reg_id) & Registration::event_id.eq(event.id),
    )
    .await?
    .ok_or_else(|| laravel::abort(404))?;

    let path = reg
        .payment_proof_path
        .as_deref()
        .ok_or_else(|| laravel::abort(404))?;

    storage::response(path)
}

pub async fn approve(
    Params((event_id, reg_id)): Params<(i64, i64)>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    let event = authorize_event_owner(event_id, &user).await?;
    expire_stale_qris_reservations().await?;

    enum ApproveOutcome {
        AlreadyPaid,
        NotApprovable(String),
        QuotaExceeded,
        Approved { email_id: Option<i64>, bib: String },
    }

    let guest_prefix = route!(guest_tickets::show, "__TOKEN__")?;
    let claim_base_url = route!(ticket_claims::show)?;

    let outcome = db::transaction(async |tx| {
        let now = laravel::now().timestamp();
        let reg_opt = db::query!(
            tx,
            "SELECT id, category_id, ticket_email, guest_view_token_encrypted,
                    participant_display_name, bib_number, payment_status
             FROM registrations
             WHERE id = {reg_id} AND event_id = {event.id}
             FOR UPDATE"
        )
        .select_one_as::<LockedOrderRegistration>()
        .await?;

        let Some(reg) = reg_opt else {
            return Err(laravel::abort(404));
        };

        if reg.payment_status == "paid" && reg.bib_number.is_some() {
            return Ok(ApproveOutcome::AlreadyPaid);
        }

        if reg.payment_status != "proof_in_review" && reg.payment_status != "pending_payment" {
            return Ok(ApproveOutcome::NotApprovable(
                "Status pesanan ini tidak dapat disetujui lagi.".to_owned(),
            ));
        }

        let cat_opt = db::query!(
            tx,
            "SELECT id, code, capacity, confirmed_count
             FROM event_categories
             WHERE id = {reg.category_id}
             FOR UPDATE"
        )
        .select_one_as::<LockedOrderCategory>()
        .await?;

        let Some(cat) = cat_opt else {
            return Err(laravel::abort(404));
        };

        if cat.confirmed_count >= cat.capacity {
            return Ok(ApproveOutcome::QuotaExceeded);
        }

        let category_model = EventCategory::find_or_fail(cat.id).await?;
        let bib = next_bib_number_tx(tx, event.id, &cat.code).await?;
        let rpc_token = new_rpc_token(&event.slug, &bib);
        let rpc_expires = now.plus(45.days());

        db::query!(
            tx,
            "UPDATE event_categories
             SET confirmed_count = confirmed_count + 1,
                 active_reserved_count = GREATEST(0, active_reserved_count - 1),
                 updated_at = {now}
             WHERE id = {cat.id}"
        )
        .update()
        .await?;

        db::query!(
            tx,
            "UPDATE registrations
             SET status = 'confirmed',
                 payment_status = 'paid',
                 payment_reviewed_at = {now},
                 payment_reviewed_by = {user.id},
                 payment_rejection_reason = NULL,
                 bib_number = {bib},
                 rpc_token = {rpc_token},
                 rpc_token_expires_at = {rpc_expires},
                 confirmed_at = {now},
                 updated_at = {now}
             WHERE id = {reg.id}"
        )
        .update()
        .await?;

        let mut email_id = None;
        if let Some(recipient) = reg.ticket_email.as_deref() {
            let claim_token = issue_claim_token_tx(
                tx,
                reg.id,
                recipient,
                now,
                "qris_approved",
                "Panitia menyetujui pembayaran QRIS dan menerbitkan tiket aktif.",
            )
            .await?;
            let claim_url = format!("{claim_base_url}?token={claim_token}");
            let guest_url = reg
                .guest_view_token_encrypted
                .as_deref()
                .and_then(|enc| crypt::decrypt_string(enc).ok())
                .map(|raw| guest_prefix.replace("__TOKEN__", &raw))
                .unwrap_or_else(|| route!(crate::http::handlers::events::show, &event.slug).unwrap_or_default());

            let id = enqueue_confirmation_email_tx(
                tx,
                ConfirmationEmailInput {
                    registration_id: reg.id,
                    event: &event,
                    category: &category_model,
                    participant_name: &reg.participant_display_name,
                    recipient_email: recipient,
                    bib_number: &bib,
                    rpc_token: &rpc_token,
                    guest_url: &guest_url,
                    claim_url: &claim_url,
                    kind: "ticket_confirmed",
                    now,
                },
            )
            .await?;
            email_id = Some(id);
        }

        Ok(ApproveOutcome::Approved { email_id, bib })
    })
    .await?;

    match outcome {
        ApproveOutcome::AlreadyPaid => Ok(redirect!(index, event_id).with(
            "status",
            "Pesanan ini sudah disetujui sebelumnya.",
        )),
        ApproveOutcome::NotApprovable(msg) => Ok(redirect!(index, event_id).with("error", msg)),
        ApproveOutcome::QuotaExceeded => Ok(redirect!(index, event_id).with(
            "error",
            "Kuota terkonfirmasi sudah penuh.",
        )),
        ApproveOutcome::Approved { email_id, bib } => {
            if let Some(id) = email_id {
                deliver_outbox_email(id).await;
            }
            Ok(redirect!(index, event_id).with(
                "status",
                format!("Pembayaran disetujui. BIB {bib} diterbitkan dan dikirim ke email peserta."),
            ))
        }
    }
}

pub async fn reject(
    Params((event_id, reg_id)): Params<(i64, i64)>,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<RejectOrder>,
) -> laravel::Result<Redirect> {
    let event = authorize_event_owner(event_id, &user).await?;

    let reason = form
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Bukti pembayaran belum sesuai nominal atau belum terbaca.")
        .to_owned();

    enum RejectOutcome {
        AlreadyTerminal,
        Rejected,
    }

    let outcome = db::transaction(async |tx| {
        let now = laravel::now().timestamp();
        let reg_opt = db::query!(
            tx,
            "SELECT id, category_id, ticket_email, guest_view_token_encrypted,
                    participant_display_name, bib_number, payment_status
             FROM registrations
             WHERE id = {reg_id} AND event_id = {event.id}
             FOR UPDATE"
        )
        .select_one_as::<LockedOrderRegistration>()
        .await?;

        let Some(reg) = reg_opt else {
            return Err(laravel::abort(404));
        };

        if reg.payment_status != "pending_payment" && reg.payment_status != "proof_in_review" {
            return Ok(RejectOutcome::AlreadyTerminal);
        }

        db::query!(
            tx,
            "UPDATE registrations
             SET status = 'rejected',
                 payment_status = 'rejected',
                 payment_reviewed_at = {now},
                 payment_reviewed_by = {user.id},
                 payment_rejection_reason = {reason},
                 updated_at = {now}
             WHERE id = {reg.id}"
        )
        .update()
        .await?;

        db::query!(
            tx,
            "UPDATE event_categories
             SET active_reserved_count = GREATEST(0, active_reserved_count - 1),
                 updated_at = {now}
             WHERE id = {reg.category_id}"
        )
        .update()
        .await?;

        Ok(RejectOutcome::Rejected)
    })
    .await?;

    match outcome {
        RejectOutcome::AlreadyTerminal => Ok(redirect!(index, event_id).with(
            "status",
            "Status pesanan ini tidak berubah karena sudah final atau ditolak sebelumnya.",
        )),
        RejectOutcome::Rejected => Ok(redirect!(index, event_id).with(
            "status",
            "Pembayaran ditolak dan kuota reservasi dilepaskan.",
        )),
    }
}
