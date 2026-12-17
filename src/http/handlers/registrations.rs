use crate::actions::tickets::{
    ConfirmationEmailInput, deliver_outbox_email, enqueue_confirmation_email_tx,
    enqueue_qris_pending_email_tx, expire_stale_qris_reservations, issue_claim_token_tx,
    issue_guest_tokens, new_rpc_token, next_bib_number_tx,
};
use crate::http::handlers::guest_tickets;
use crate::http::handlers::presenters::present_event_detail;
use crate::http::handlers::ticket_claims;
use crate::models::{Event, EventCategory, Tenant, User};
use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::ValidRequest;
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
pub struct StoreRegistration {
    pub category_id: i64,
    #[validate(required, min_length(2), max_length(100))]
    pub participant_name: String,
    #[serde(default)]
    pub bib_display_name: Option<String>,
    #[transform(lowercase)]
    #[validate(required, email, max_length(180))]
    pub ticket_email: String,
    #[serde(default)]
    pub participant_phone: Option<String>,
    #[serde(default)]
    pub emergency_contact_name: Option<String>,
    #[serde(default)]
    pub emergency_contact_phone: Option<String>,
    #[serde(default)]
    pub jersey_size: Option<String>,
    #[serde(default)]
    pub waiver_version: Option<String>,
    #[validate(accepted)]
    pub consent: bool,
    #[validate(required, min_length(8), max_length(120))]
    pub idempotency_key: String,
}

#[derive(Debug, db::FromRow)]
struct LockedCategory {
    id: i64,
    code: String,
    price_idr: i32,
    fee_idr: i32,
    capacity: i32,
    confirmed_count: i32,
    active_reserved_count: i32,
}

#[derive(Debug, db::FromRow)]
struct ExistingIdemRow {
    id: i64,
    category_id: i64,
    ticket_email: Option<String>,
    guest_view_token_encrypted: Option<String>,
}

enum TxRegOutcome {
    RedirectGuest(String, Option<i64>, String),
    IdempotencyConflict,
    InvalidCategory(String),
    EventClosed(String),
    QuotaFull(String),
}

#[laravel::query]
pub struct RegisterQuery {
    #[serde(default)]
    pub category: Option<String>,
}

pub async fn create(
    Params(slug): Params<String>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Page> {
    expire_stale_qris_reservations().await?;

    let event = Event::first_where(Event::slug.eq(slug.as_str()) & Event::status.eq("published"))
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let tenant = Tenant::find(event.tenant_id).await?;

    let categories = EventCategory::query()
        .filter(EventCategory::event_id.eq(event.id))
        .order_by(EventCategory::sort_order.asc())
        .get()
        .await?;

    let q: RegisterQuery = request
        .query()
        .await
        .unwrap_or(RegisterQuery { category: None });
    let selected_code = q.category.unwrap_or_default().trim().to_uppercase();
    let default_category_id = categories
        .iter()
        .find(|c| c.code.to_uppercase() == selected_code)
        .or_else(|| categories.iter().find(|c| c.remaining_quota() > 0))
        .or_else(|| categories.first())
        .map(|c| c.id);

    let current_user = auth.user().await?;
    let detail = present_event_detail(
        &event,
        tenant.as_ref(),
        &categories,
        false,
        false,
        laravel::now().timestamp(),
    );
    let prefill_name = current_user
        .as_ref()
        .map(|u| u.name.clone())
        .unwrap_or_default();
    let prefill_bib_name = current_user
        .as_ref()
        .map(|u| u.effective_display_name().to_owned())
        .unwrap_or_default();
    let prefill_email = current_user
        .as_ref()
        .map(|u| u.email.clone())
        .unwrap_or_default();
    let prefill_phone = current_user
        .as_ref()
        .and_then(|u| u.phone.clone())
        .unwrap_or_default();
    let initial_key = laravel::str::uuid().to_string();
    let return_url = if selected_code.is_empty() {
        format!("/event/{}/daftar", event.slug)
    } else {
        format!("/event/{}/daftar?category={selected_code}", event.slug)
    };

    Ok(inertia::render(
        "EventRegister",
        props! {
            event => detail,
            defaultCategoryId => default_category_id,
            prefillName => prefill_name,
            prefillBibName => prefill_bib_name,
            prefillEmail => prefill_email,
            prefillPhone => prefill_phone,
            initialIdempotencyKey => initial_key,
            loginReturnUrl => return_url,
        },
    ))
}

pub async fn store(
    Params(slug): Params<String>,
    auth: Auth<User>,
    form: ValidRequest<StoreRegistration>,
) -> laravel::Result<Response> {
    expire_stale_qris_reservations().await?;

    let event = Event::first_where(Event::slug.eq(slug.as_str()) & Event::status.eq("published"))
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let normalized_jersey = normalize_jersey(form.jersey_size.as_deref());
    let cleaned_name = form.participant_name.trim().to_owned();
    let cleaned_bib_name = form
        .bib_display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(24).collect::<String>())
        .unwrap_or_else(|| cleaned_name.chars().take(24).collect::<String>());
    let cleaned_email = form.ticket_email.trim().to_lowercase();
    let cleaned_phone = form
        .participant_phone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let cleaned_ec_name = form
        .emergency_contact_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let cleaned_ec_phone = form
        .emergency_contact_phone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let waiver_ver = form
        .waiver_version
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(event.waiver_version.as_str())
        .to_owned();
    let cleaned_idem = form.idempotency_key.trim().to_owned();
    let category_id_input = form.category_id;
    let wants_json = form.request().wants_json() && form.request().header("x-inertia").is_none();
    let current_user = auth.user().await?;
    let base_guest_prefix = route!(guest_tickets::show, "__TOKEN__")?;
    let claim_base_url = route!(ticket_claims::show)?;

    let outcome = db::transaction(async |tx| {
        let now = laravel::now().timestamp();

        let existing_idem = db::query!(
            tx,
            "SELECT id, category_id, ticket_email, guest_view_token_encrypted
             FROM registrations
             WHERE event_id = {event.id} AND idempotency_key = {cleaned_idem}
             LIMIT 1"
        )
        .select_one_as::<ExistingIdemRow>()
        .await?;

        if let Some(existing) = existing_idem {
            let same_payload = existing.category_id == category_id_input
                && existing.ticket_email.as_deref() == Some(cleaned_email.as_str());
            if !same_payload {
                return Ok(TxRegOutcome::IdempotencyConflict);
            }
            if let Some(enc) = existing.guest_view_token_encrypted.as_deref()
                && let Ok(raw_guest) = laravel::crypt::decrypt_string(enc)
            {
                return Ok(TxRegOutcome::RedirectGuest(
                    raw_guest,
                    None,
                    "Pendaftaran kamu sudah tercatat sebelumnya.".to_owned(),
                ));
            }
            let (raw_guest, hash, encrypted) = issue_guest_tokens()?;
            db::query!(
                tx,
                "UPDATE registrations
                 SET guest_view_token_hash = {hash},
                     guest_view_token_encrypted = {encrypted},
                     updated_at = {now}
                 WHERE id = {existing.id}"
            )
            .update()
            .await?;
            return Ok(TxRegOutcome::RedirectGuest(
                raw_guest,
                None,
                "Pendaftaran kamu sudah tercatat sebelumnya.".to_owned(),
            ));
        }

        let locked_cat = db::query!(
            tx,
            "SELECT id, code, price_idr, fee_idr, capacity, confirmed_count, active_reserved_count
             FROM event_categories
             WHERE id = {category_id_input} AND event_id = {event.id}
             FOR UPDATE"
        )
        .select_one_as::<LockedCategory>()
        .await?;

        let Some(cat_locked) = locked_cat else {
            return Ok(TxRegOutcome::InvalidCategory(
                "Kategori yang dipilih tidak valid untuk acara ini.".to_owned(),
            ));
        };

        if event.registration_state(now) != "open" {
            return Ok(TxRegOutcome::EventClosed(
                "Pendaftaran acara belum dibuka atau sudah ditutup.".to_owned(),
            ));
        }

        if cat_locked.confirmed_count + cat_locked.active_reserved_count >= cat_locked.capacity {
            return Ok(TxRegOutcome::QuotaFull(
                "Maaf, kuota kategori ini baru saja habis.".to_owned(),
            ));
        }

        let category_model = EventCategory::find_or_fail(cat_locked.id).await?;

        let mut attached_user_id: Option<i64> = None;
        if let Some(ref user) = current_user
            && user.email.eq_ignore_ascii_case(&cleaned_email)
        {
            let existing_user_ticket = db::query!(
                tx,
                "SELECT id FROM registrations
                 WHERE event_id = {event.id} AND user_id = {user.id}
                 LIMIT 1"
            )
            .scalar::<i64>()
            .await?;
            if existing_user_ticket.is_none() {
                attached_user_id = Some(user.id);
            }
        }

        let (raw_guest, guest_hash, guest_encrypted) = issue_guest_tokens()?;
        let guest_url = base_guest_prefix.replace("__TOKEN__", &raw_guest);
        let claimed_at = attached_user_id.map(|_| now);
        let subtotal = cat_locked.price_idr;
        let fee = cat_locked.fee_idr;
        let total = subtotal + fee;

        if cat_locked.price_idr <= 0 {
            let bib = next_bib_number_tx(tx, event.id, &cat_locked.code).await?;
            let rpc_token = new_rpc_token(&event.slug, &bib);
            let rpc_expires = now.plus(45.days());

            db::query!(
                tx,
                "UPDATE event_categories
                 SET confirmed_count = confirmed_count + 1, updated_at = {now}
                 WHERE id = {cat_locked.id}"
            )
            .update()
            .await?;

            let reg_id = db::query!(
                tx,
                "INSERT INTO registrations
                    (event_id, category_id, user_id, ticket_email, guest_view_token_hash,
                     guest_view_token_encrypted, participant_display_name, bib_display_name,
                     participant_phone, emergency_contact_name, emergency_contact_phone,
                     bib_number, jersey_size, status, payment_status, subtotal_idr, fee_idr,
                     discount_idr, total_idr, idempotency_key, consent_accepted_at,
                     waiver_version, waiver_accepted_at, claimed_at, confirmed_at, rpc_status,
                     rpc_token, rpc_token_expires_at, attendance_status, created_at, updated_at)
                 VALUES
                    ({event.id}, {cat_locked.id}, {attached_user_id}, {cleaned_email}, {guest_hash},
                     {guest_encrypted}, {cleaned_name}, {cleaned_bib_name},
                     {cleaned_phone}, {cleaned_ec_name}, {cleaned_ec_phone},
                     {bib}, {normalized_jersey}, 'confirmed', 'free', {subtotal}, {fee},
                     0, {total}, {cleaned_idem}, {now},
                     {waiver_ver}, {now}, {claimed_at}, {now}, 'pending',
                     {rpc_token}, {rpc_expires}, 'none', {now}, {now})
                 RETURNING id"
            )
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg("Failed to insert free registration"))?;

            let claim_token = issue_claim_token_tx(
                tx,
                reg_id,
                &cleaned_email,
                now,
                "registration_confirmed",
                "Tiket gratis terkonfirmasi dengan tautan klaim opsional.",
            )
            .await?;
            let claim_url = format!("{claim_base_url}?token={claim_token}");

            let email_id = enqueue_confirmation_email_tx(
                tx,
                ConfirmationEmailInput {
                    registration_id: reg_id,
                    event: &event,
                    category: &category_model,
                    participant_name: &cleaned_name,
                    recipient_email: &cleaned_email,
                    bib_number: &bib,
                    rpc_token: &rpc_token,
                    guest_url: &guest_url,
                    claim_url: &claim_url,
                    kind: "ticket_confirmed",
                    now,
                },
            )
            .await?;

            Ok(TxRegOutcome::RedirectGuest(
                raw_guest,
                Some(email_id),
                format!("Kamu terdaftar! Nomor BIB {bib} aktif dan konfirmasi dikirim ke email."),
            ))
        } else {
            let payment_ref = format!("PAY-{}-{}", event.id, laravel::str::random(6).to_uppercase());
            let payment_expires_at = now.plus(45.minutes());

            db::query!(
                tx,
                "UPDATE event_categories
                 SET active_reserved_count = active_reserved_count + 1, updated_at = {now}
                 WHERE id = {cat_locked.id}"
            )
            .update()
            .await?;

            let reg_id = db::query!(
                tx,
                "INSERT INTO registrations
                    (event_id, category_id, user_id, ticket_email, guest_view_token_hash,
                     guest_view_token_encrypted, participant_display_name, bib_display_name,
                     participant_phone, emergency_contact_name, emergency_contact_phone,
                     jersey_size, status, payment_status, subtotal_idr, fee_idr, discount_idr,
                     total_idr, payment_reference, payment_expires_at, idempotency_key,
                     consent_accepted_at, waiver_version, waiver_accepted_at, claimed_at,
                     rpc_status, attendance_status, created_at, updated_at)
                 VALUES
                    ({event.id}, {cat_locked.id}, {attached_user_id}, {cleaned_email}, {guest_hash},
                     {guest_encrypted}, {cleaned_name}, {cleaned_bib_name},
                     {cleaned_phone}, {cleaned_ec_name}, {cleaned_ec_phone},
                     {normalized_jersey}, 'pending_payment', 'pending_payment', {subtotal}, {fee},
                     0, {total}, {payment_ref}, {payment_expires_at}, {cleaned_idem},
                     {now}, {waiver_ver}, {now}, {claimed_at}, 'pending', 'none', {now}, {now})
                 RETURNING id"
            )
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg("Failed to insert QRIS registration"))?;

            let email_id = enqueue_qris_pending_email_tx(
                tx,
                reg_id,
                &event,
                &category_model,
                &cleaned_name,
                &cleaned_email,
                &payment_ref,
                &guest_url,
                now,
            )
            .await?;

            Ok(TxRegOutcome::RedirectGuest(
                raw_guest,
                Some(email_id),
                "Kuota diamankan sementara 45 menit. Selesaikan pembayaran QRIS dan unggah bukti."
                    .to_owned(),
            ))
        }
    })
    .await?;

    match outcome {
        TxRegOutcome::RedirectGuest(raw_guest, email_id, message) => {
            if let Some(id) = email_id {
                deliver_outbox_email(id).await;
            }
            if wants_json {
                let url = route!(guest_tickets::show, raw_guest)?;
                return Ok(Json(json!({ "guestUrl": url, "message": message })).into_response());
            }
            Ok(redirect!(guest_tickets::show, raw_guest)
                .with("status", message)
                .into_response())
        }
        TxRegOutcome::IdempotencyConflict => Ok(Json(json!({
            "message": "Kunci permintaan ini sudah digunakan untuk data pendaftaran berbeda."
        }))
        .with_status(StatusCode::CONFLICT)
        .into_response()),
        TxRegOutcome::InvalidCategory(msg)
        | TxRegOutcome::EventClosed(msg)
        | TxRegOutcome::QuotaFull(msg) => {
            if wants_json {
                return Ok(Json(json!({ "message": msg }))
                    .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                    .into_response());
            }
            Ok(Redirect::back().with("error", msg).into_response())
        }
    }
}

fn normalize_jersey(input: Option<&str>) -> Option<String> {
    let clean = input?.trim().to_uppercase();
    if ["XS", "S", "M", "L", "XL", "XXL"].contains(&clean.as_str()) {
        Some(clean)
    } else {
        None
    }
}

pub async fn create_legacy(
    slug: Params<String>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Page> {
    create(slug, auth, request).await
}

pub async fn store_legacy(
    slug: Params<String>,
    auth: Auth<User>,
    form: ValidRequest<StoreRegistration>,
) -> laravel::Result<Response> {
    store(slug, auth, form).await
}
