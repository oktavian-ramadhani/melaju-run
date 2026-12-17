use app::models::{Event, EventCategory, Registration, TicketClaimToken, TicketEmail, User};
use app::seeders;
use app::support::tokens::sha256_hex;
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn extract_guest_token(location: &str) -> String {
    location
        .rsplit('/')
        .next()
        .expect("guest token segment")
        .split('?')
        .next()
        .unwrap_or("")
        .to_owned()
}

fn extract_claim_token(body_text: &str) -> String {
    let idx = body_text
        .find("/tickets/claim?token=")
        .expect("claim link in confirmation email");
    let tail = &body_text[idx + "/tickets/claim?token=".len()..];
    tail.split(|ch: char| ch.is_whitespace() || ch == '"' || ch == '\'' || ch == '<')
        .next()
        .unwrap_or("")
        .to_owned()
}

#[laravel::test]
async fn guest_free_registration_issues_bib_qr_and_outbox_email_without_account(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let event = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("testrun2027");
    let cat_5k = EventCategory::first_where(
        EventCategory::event_id.eq(event.id) & EventCategory::code.eq("5K"),
    )
    .await?
    .expect("5K category");

    let initial_confirmed = cat_5k.confirmed_count;
    let idem_key = format!("idem-free-{}", str::random(12));

    let resp = app
        .post("/e/testrun2027/registrations")
        .form([
            ("category_id", cat_5k.id.to_string().as_str()),
            ("participant_name", "Raka Santoso"),
            ("ticket_email", "raka.santoso@example.com"),
            ("jersey_size", "L"),
            ("consent", "true"),
            ("idempotency_key", idem_key.as_str()),
        ])
        .await;

    resp.assert_redirect();
    let location = resp
        .header("location")
        .expect("redirect location to guest ticket")
        .to_owned();
    assert!(location.contains("/tickets/guest/"));

    let updated_cat = EventCategory::find_or_fail(cat_5k.id).await?;
    assert_eq!(updated_cat.confirmed_count, initial_confirmed + 1);

    let guest_token = extract_guest_token(&location);
    let reg = Registration::first_where(
        Registration::guest_view_token_hash.eq(sha256_hex(&guest_token).as_str()),
    )
    .await?
    .expect("guest registration created");

    assert!(reg.user_id.is_none());
    assert_eq!(reg.status, "confirmed");
    assert_eq!(reg.payment_status, "free");
    assert!(reg.bib_number.is_some());
    assert!(reg.rpc_token.is_some());

    let outbox = TicketEmail::first_where(TicketEmail::registration_id.eq(reg.id))
        .await?
        .expect("confirmation outbox email");
    assert_eq!(outbox.recipient_email, "raka.santoso@example.com");
    assert!(outbox.body_html.contains("<svg"));
    assert!(outbox.body_html.contains("Hubungkan tiket ini dengan akun kamu"));
    assert!(outbox.body_text.contains(reg.bib_number.as_deref().unwrap()));

    app.get(&location)
        .await
        .assert_ok()
        .assert_inertia()
        .component("GuestTicket")
        .equals("ticket.bibNumber", reg.bib_number.unwrap().as_str())
        .equals("ticket.claimConnected", false);

    Ok(())
}

#[laravel::test]
async fn concurrent_last_slot_war_never_oversells_and_idempotency_is_enforced(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let event = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("testrun2027");
    let cat_5k = EventCategory::first_where(
        EventCategory::event_id.eq(event.id) & EventCategory::code.eq("5K"),
    )
    .await?
    .expect("5K category");

    let one_slot_capacity = cat_5k.confirmed_count + 1;
    db::query!("UPDATE event_categories SET capacity = {one_slot_capacity} WHERE id = {cat_5k.id}")
        .update()
        .await?;

    let req1 = app
        .post("/e/testrun2027/registrations")
        .header("Accept", "application/json")
        .form([
            ("category_id", cat_5k.id.to_string().as_str()),
            ("participant_name", "Pelari Satu"),
            ("ticket_email", "pelari1@example.com"),
            ("consent", "true"),
            ("idempotency_key", "race-idem-key-1111"),
        ]);

    let req2 = app
        .post("/e/testrun2027/registrations")
        .header("Accept", "application/json")
        .form([
            ("category_id", cat_5k.id.to_string().as_str()),
            ("participant_name", "Pelari Dua"),
            ("ticket_email", "pelari2@example.com"),
            ("consent", "true"),
            ("idempotency_key", "race-idem-key-2222"),
        ]);

    let (res1, res2) = tokio::join!(req1, req2);
    let statuses = [res1.status().as_u16(), res2.status().as_u16()];
    assert_eq!(
        statuses.iter().filter(|&&s| s == 200).count(),
        1,
        "exactly one concurrent request should claim the last slot, got {:?}",
        statuses
    );
    assert_eq!(
        statuses.iter().filter(|&&s| s == 422).count(),
        1,
        "the losing concurrent request must fail with 422 quota full"
    );

    let after = EventCategory::find_or_fail(cat_5k.id).await?;
    assert_eq!(after.confirmed_count, one_slot_capacity);

    // Retry same idempotency_key with same payload returns 200 without new row
    let retry_ok = app
        .post("/e/testrun2027/registrations")
        .header("Accept", "application/json")
        .form([
            ("category_id", cat_5k.id.to_string().as_str()),
            ("participant_name", "Pelari Sama"),
            ("ticket_email", if res1.status().as_u16() == 200 { "pelari1@example.com" } else { "pelari2@example.com" }),
            ("consent", "true"),
            ("idempotency_key", if res1.status().as_u16() == 200 { "race-idem-key-1111" } else { "race-idem-key-2222" }),
        ])
        .await;
    retry_ok.assert_ok();

    // Reuse winning idempotency_key with DIFFERENT email returns 409 Conflict
    let mismatch = app
        .post("/e/testrun2027/registrations")
        .header("Accept", "application/json")
        .form([
            ("category_id", cat_5k.id.to_string().as_str()),
            ("participant_name", "Pihak Lain"),
            ("ticket_email", "penyusup@example.com"),
            ("consent", "true"),
            ("idempotency_key", if res1.status().as_u16() == 200 { "race-idem-key-1111" } else { "race-idem-key-2222" }),
        ])
        .await;
    assert_eq!(mismatch.status().as_u16(), 409);

    Ok(())
}

#[laravel::test]
async fn qris_manual_flow_approve_and_reject_are_idempotent(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let event = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("testrun2027");
    let cat_10k = EventCategory::first_where(
        EventCategory::event_id.eq(event.id) & EventCategory::code.eq("10K"),
    )
    .await?
    .expect("10K category");
    let organizer = User::first_where(User::email.eq("testrun202@gmail.com"))
        .await?
        .expect("organizer");

    // 1. Register paid 10K guest -> pending_payment, reserves slot, no BIB yet
    let reg_resp = app
        .post("/e/testrun2027/registrations")
        .form([
            ("category_id", cat_10k.id.to_string().as_str()),
            ("participant_name", "Sinta Dewi"),
            ("ticket_email", "sinta.dewi@example.com"),
            ("consent", "true"),
            ("idempotency_key", "qris-idem-approve-001"),
        ])
        .await;
    reg_resp.assert_redirect();

    let guest_url = reg_resp.header("location").expect("guest url").to_owned();
    let guest_token = extract_guest_token(&guest_url);

    let after_reserve = EventCategory::find_or_fail(cat_10k.id).await?;
    assert_eq!(after_reserve.active_reserved_count, 1);
    assert_eq!(after_reserve.confirmed_count, 0);

    let reg = Registration::first_where(
        Registration::guest_view_token_hash.eq(sha256_hex(&guest_token).as_str()),
    )
    .await?
    .expect("10k reg");
    assert_eq!(reg.payment_status, "pending_payment");
    assert!(reg.bib_number.is_none());

    // 2. Upload receipt image -> proof_in_review
    let proof_url = format!("/tickets/guest/{guest_token}/proof");
    app.post(&proof_url)
        .attach("proof_image", Attachment::fake_image("bukti.png", 64, 64))
        .await
        .assert_redirect();

    let reviewed_reg = Registration::find_or_fail(reg.id).await?;
    assert_eq!(reviewed_reg.payment_status, "proof_in_review");

    // 3. Organizer approves -> confirmed + BIB + confirmed_count=1, reserved=0
    let approve_url = format!("/client/events/{}/orders/{}/approve", event.id, reg.id);
    app.post(&approve_url)
        .acting_as(&organizer)
        .await
        .assert_redirect();

    let paid_reg = Registration::find_or_fail(reg.id).await?;
    assert_eq!(paid_reg.payment_status, "paid");
    assert_eq!(paid_reg.status, "confirmed");
    assert!(paid_reg.bib_number.is_some());
    let issued_bib = paid_reg.bib_number.clone();

    // Double approve must be idempotent
    app.post(&approve_url)
        .acting_as(&organizer)
        .await
        .assert_redirect();

    let after_double = EventCategory::find_or_fail(cat_10k.id).await?;
    assert_eq!(after_double.confirmed_count, 1);
    assert_eq!(after_double.active_reserved_count, 0);
    assert_eq!(Registration::find_or_fail(reg.id).await?.bib_number, issued_bib);

    // 4. Reject flow releases reservation once and never goes negative
    let reg2_resp = app
        .post("/e/testrun2027/registrations")
        .form([
            ("category_id", cat_10k.id.to_string().as_str()),
            ("participant_name", "Deni Kusuma"),
            ("ticket_email", "deni.kusuma@example.com"),
            ("consent", "true"),
            ("idempotency_key", "qris-idem-reject-002"),
        ])
        .await;
    let tok2 = extract_guest_token(reg2_resp.header("location").expect("loc2"));
    let reg2 = Registration::first_where(
        Registration::guest_view_token_hash.eq(sha256_hex(&tok2).as_str()),
    )
    .await?
    .expect("reg2");

    let reject_url = format!("/client/events/{}/orders/{}/reject", event.id, reg2.id);
    app.post(&reject_url)
        .acting_as(&organizer)
        .form([("reason", "Nominal kurang")])
        .await
        .assert_redirect();
    app.post(&reject_url)
        .acting_as(&organizer)
        .form([("reason", "Nominal kurang")])
        .await
        .assert_redirect();

    let final_cat = EventCategory::find_or_fail(cat_10k.id).await?;
    assert_eq!(final_cat.active_reserved_count, 0);
    assert_eq!(final_cat.confirmed_count, 1);
    assert_eq!(
        Registration::find_or_fail(reg2.id).await?.payment_status,
        "rejected"
    );

    Ok(())
}

#[laravel::test]
async fn claim_security_redirect_register_switch_resend_and_single_scope(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let ev1 = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("ev1");
    let cat1 = EventCategory::first_where(
        EventCategory::event_id.eq(ev1.id) & EventCategory::code.eq("5K"),
    )
    .await?
    .expect("cat1");

    let now = laravel::now().timestamp();
    let ev2 = create!(Event {
        tenant_id: ev1.tenant_id,
        slug: "event-kedua-claim-test",
        name: "Event Kedua Claim Test",
        city: "Surakarta",
        venue: "Manahan",
        meeting_point: "Gate A",
        status: "published",
        summary: "Event kedua untuk uji cakupan klaim tiket.",
        registration_opens_at: now.minus(1.days()),
        registration_closes_at: now.plus(10.days()),
        rpc_location: "Selasar Manahan",
        rpc_schedule_label: "Sabtu 10:00",
        main_session_starts_at: now.plus(14.days()),
        route_summary: "Loop 5K",
        route_revision_label: "Rev 1",
    })
    .await?;
    let cat2 = create!(EventCategory {
        event_id: ev2.id,
        code: "5K",
        name: "5K Gratis Test",
        price_idr: 0,
        fee_idr: 0,
        capacity: 50,
        flag_off_label: "06:00 WIB",
    })
    .await?;

    // Register two free tickets under the same guest email across two different events
    let r1 = app
        .post("/e/testrun2027/registrations")
        .form([
            ("category_id", cat1.id.to_string().as_str()),
            ("participant_name", "Nadia Sari"),
            ("ticket_email", "nadia.sari@example.com"),
            ("consent", "true"),
            ("idempotency_key", "claim-scope-ev1-001"),
        ])
        .await;
    let tok1 = extract_guest_token(r1.header("location").expect("loc1"));
    let reg1 = Registration::first_where(
        Registration::guest_view_token_hash.eq(sha256_hex(&tok1).as_str()),
    )
    .await?
    .expect("reg1");

    let r2 = app
        .post("/e/event-kedua-claim-test/registrations")
        .form([
            ("category_id", cat2.id.to_string().as_str()),
            ("participant_name", "Nadia Sari"),
            ("ticket_email", "nadia.sari@example.com"),
            ("consent", "true"),
            ("idempotency_key", "claim-scope-ev2-002"),
        ])
        .await;
    let tok2 = extract_guest_token(r2.header("location").expect("loc2"));
    let reg2 = Registration::first_where(
        Registration::guest_view_token_hash.eq(sha256_hex(&tok2).as_str()),
    )
    .await?
    .expect("reg2");

    let old_rpc_token = reg1.rpc_token.clone().expect("rpc1");
    let email1 = TicketEmail::first_where(TicketEmail::registration_id.eq(reg1.id))
        .await?
        .expect("email1");
    let claim_tok1 = extract_claim_token(&email1.body_text);

    // Expire claim_tok1 artificially and test resend preserves RPC QR
    let expired_ts = laravel::now().timestamp().minus(1.days());
    db::query!(
        "UPDATE ticket_claim_tokens SET expires_at = {expired_ts} WHERE registration_id = {reg1.id}"
    )
    .update()
    .await?;

    let resend_url = format!("/tickets/guest/{tok1}/resend-claim");
    app.post(&resend_url).await.assert_redirect();

    let reg1_after_resend = Registration::find_or_fail(reg1.id).await?;
    assert_eq!(reg1_after_resend.rpc_token.as_deref(), Some(old_rpc_token.as_str()));

    let latest_email = TicketEmail::query()
        .filter(TicketEmail::registration_id.eq(reg1.id))
        .order_by(TicketEmail::id.desc())
        .first()
        .await?
        .expect("resent email");
    let fresh_claim_tok = extract_claim_token(&latest_email.body_text);
    assert_ne!(fresh_claim_tok, claim_tok1);

    // GET /tickets/claim?token=... strips token via 302 redirect and does NOT bind user_id on GET
    let claim_hit = app
        .get(format!("/tickets/claim?token={fresh_claim_tok}"))
        .await;
    claim_hit.assert_redirect_to("/tickets/claim");
    assert!(Registration::find_or_fail(reg1.id).await?.user_id.is_none());

    // Wrong logged-in user sees wrong_account and switch-account preserves claim session
    let oktavian = User::first_where(User::email.eq("demo.oktavianramadhani@melaju.run"))
        .await?
        .expect("oktavian");
    let wrong_session = app
        .get(format!("/tickets/claim?token={fresh_claim_tok}"))
        .acting_as(&oktavian)
        .await;
    app.get("/tickets/claim")
        .acting_as(&oktavian)
        .with_cookies_from(&wrong_session)
        .await
        .assert_ok()
        .assert_inertia()
        .component("TicketClaim")
        .equals("claimState", "wrong_account");

    let switched = app
        .post("/tickets/claim/switch-account")
        .acting_as(&oktavian)
        .with_cookies_from(&wrong_session)
        .await;
    switched.assert_redirect_to("/tickets/claim").assert_guest();

    // Register new account matching ticket_email redirects back to /tickets/claim with ready_to_confirm
    let reg_acc = app
        .post("/register")
        .with_cookies_from(&switched)
        .form([
            ("name", "Nadia Sari"),
            ("email", "nadia.sari@example.com"),
            ("password", "rahasia123"),
        ])
        .await;
    reg_acc.assert_redirect_to("/tickets/claim");

    app.get("/tickets/claim")
        .with_cookies_from(&reg_acc)
        .await
        .assert_ok()
        .assert_inertia()
        .component("TicketClaim")
        .equals("claimState", "ready_to_confirm");

    // 1-click confirm binds reg1 ONLY, leaving reg2 (second event with same email) unlinked
    app.post("/tickets/claim/confirm")
        .with_cookies_from(&reg_acc)
        .await
        .assert_redirect_to("/me/tickets");

    let nadia = User::first_where(User::email.eq("nadia.sari@example.com"))
        .await?
        .expect("nadia");
    assert_eq!(Registration::find_or_fail(reg1.id).await?.user_id, Some(nadia.id));
    assert!(Registration::find_or_fail(reg2.id).await?.user_id.is_none());

    let used_tok = TicketClaimToken::first_where(
        TicketClaimToken::token_hash.eq(sha256_hex(&fresh_claim_tok).as_str()),
    )
    .await?
    .expect("token row");
    assert!(used_tok.used_at.is_some());

    // Another account opening same claim token sees generic conflict without owner email leak
    let intruder = app
        .post("/register")
        .form([
            ("name", "Pengganggu"),
            ("email", "intruder@example.com"),
            ("password", "rahasia123"),
        ])
        .await;
    let intruder_claim = app
        .get(format!("/tickets/claim?token={fresh_claim_tok}"))
        .with_cookies_from(&intruder)
        .await;
    let conflict_view = app
        .get("/tickets/claim")
        .with_cookies_from(&intruder_claim)
        .await;
    conflict_view
        .assert_ok()
        .assert_inertia()
        .component("TicketClaim")
        .equals("claimState", "already_claimed_other");
    assert!(
        !conflict_view.text().contains("nadia.sari@example.com"),
        "conflict view must never leak real owner's email"
    );

    let confirm_conflict = app
        .post("/tickets/claim/confirm")
        .header("Accept", "application/json")
        .with_cookies_from(&intruder_claim)
        .await;
    assert_eq!(confirm_conflict.status().as_u16(), 409);

    Ok(())
}
