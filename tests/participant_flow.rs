use app::models::{Event, EventCategory, Registration, User};
use app::seeders;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str;
use laravel::testing::prelude::*;

#[laravel::test]
async fn explore_shows_published_events_and_excludes_drafts(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let testrun = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("seeded testrun2027");
    let now = laravel::now().timestamp();
    create!(Event {
        tenant_id: testrun.tenant_id,
        slug: "draf-internal-test",
        name: "Draf Internal Test",
        city: "Bandung",
        venue: "Kotabaru",
        meeting_point: "Gerbang",
        status: "draft",
        summary: "Draf tersembunyi.",
        registration_opens_at: now.minus(1.days()),
        registration_closes_at: now.plus(10.days()),
        rpc_location: "Bale Pare",
        rpc_schedule_label: "Sabtu 10:00",
        main_session_starts_at: now.plus(14.days()),
        route_summary: "Rute 5K",
        route_revision_label: "Rev 1",
    })
    .await?;

    app.get("/explore")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Explore")
        .has_count("events", 2)
        .first("events", |ev| {
            ev.equals("slug", "testrun2027")
                .equals("isDemoData", false)
                .etc()
        });

    app.get("/explore?q=Surakarta")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Explore")
        .has_count("events", 1)
        .first("events", |ev| {
            ev.equals("slug", "surakarta-melaju-2026")
                .equals("isDemoData", false)
                .etc()
        });

    app.get("/event/surakarta-melaju-2026")
        .await
        .assert_ok()
        .assert_inertia()
        .component("EventDetail")
        .equals("event.name", "Surakarta Melaju")
        .equals("event.isDemoData", false)
        .has_count("event.categories", 1)
        .equals("event.categories.0.code", "5K")
        .etc();

    app.get("/explore?q=tidak-ada-event-ini")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Explore")
        .has_count("events", 0);

    Ok(())
}

#[laravel::test]
async fn event_detail_hides_drafts_and_reports_remaining_quota(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let testrun = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("seeded testrun2027");
    let now = laravel::now().timestamp();
    create!(Event {
        tenant_id: testrun.tenant_id,
        slug: "draf-internal-test",
        name: "Draf Internal Test",
        city: "Bandung",
        venue: "Kotabaru",
        meeting_point: "Gerbang",
        status: "draft",
        summary: "Draf tersembunyi.",
        registration_opens_at: now.minus(1.days()),
        registration_closes_at: now.plus(10.days()),
        rpc_location: "Bale Pare",
        rpc_schedule_label: "Sabtu 10:00",
        main_session_starts_at: now.plus(14.days()),
        route_summary: "Rute 5K",
        route_revision_label: "Rev 1",
    })
    .await?;

    app.get("/e/draf-internal-test").await.assert_not_found();

    app.get("/e/testrun2027")
        .await
        .assert_ok()
        .assert_inertia()
        .component("EventDetail")
        .equals("event.name", "TESTRUN2027")
        .equals("event.isDemoData", false)
        .equals("event.categories.0.code", "5K")
        .equals("event.categories.0.availableQuota", 299)
        .equals("event.categories.1.code", "10K")
        .equals("event.categories.1.availableQuota", 150);

    Ok(())
}

#[laravel::test]
async fn bib_uniqueness_is_scoped_per_event(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let oktavian = User::first_where(User::email.eq("demo.oktavianramadhani@melaju.run"))
        .await?
        .expect("seeded participant");
    let event = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("seeded testrun2027 event");
    let cat = EventCategory::first_where(
        EventCategory::event_id.eq(event.id) & EventCategory::code.eq("10K"),
    )
    .await?
    .expect("seeded 10K category");
    let now = laravel::now().timestamp();
    let second_event = create!(Event {
        tenant_id: event.tenant_id,
        slug: "event-kedua-bib-test",
        name: "Event Kedua BIB Test",
        city: "Surakarta",
        venue: "Manahan",
        meeting_point: "Gate A",
        status: "published",
        summary: "Event kedua untuk uji cakupan unik nomor BIB.",
        registration_opens_at: now.minus(1.days()),
        registration_closes_at: now.plus(10.days()),
        rpc_location: "Selasar Manahan",
        rpc_schedule_label: "Sabtu 10:00",
        main_session_starts_at: now.plus(14.days()),
        route_summary: "Loop 5K",
        route_revision_label: "Rev 1",
    })
    .await?;
    let second_cat = create!(EventCategory {
        event_id: second_event.id,
        code: "5K",
        name: "5K Test",
        capacity: 100,
        flag_off_label: "06:00 WIB",
    })
    .await?;

    create!(Registration {
        event_id: event.id,
        category_id: cat.id,
        user_id: Some(oktavian.id),
        participant_display_name: "Oktavian Ramadhani",
        bib_number: Some("5101".to_owned()),
        status: "confirmed",
        rpc_status: "pending",
        rpc_token: Some(format!("mrpc_v1_ev1_{}", str::random(20))),
        rpc_token_expires_at: Some(now.plus(24.hours())),
        attendance_status: "none",
    })
    .await?;

    create!(Registration {
        event_id: second_event.id,
        category_id: second_cat.id,
        user_id: Some(oktavian.id),
        participant_display_name: "Oktavian Ramadhani",
        bib_number: Some("5101".to_owned()),
        status: "confirmed",
        rpc_status: "pending",
        rpc_token: Some(format!("mrpc_v1_ev2_{}", str::random(20))),
        rpc_token_expires_at: Some(now.plus(24.hours())),
        attendance_status: "none",
    })
    .await?;

    let regs_5101 = Registration::query()
        .filter(Registration::bib_number.eq("5101"))
        .count()
        .await?;
    assert_eq!(regs_5101, 2);

    let extra_user = User::factory().create().await?;

    let duplicate = create!(Registration {
        event_id: event.id,
        category_id: cat.id,
        user_id: Some(extra_user.id),
        participant_display_name: "Pelari Kedua",
        bib_number: Some("5101".to_owned()),
        status: "confirmed",
        rpc_status: "pending",
        rpc_token: Some(format!("mrpc_v1_dup_{}", str::random(20))),
        rpc_token_expires_at: Some(laravel::now().timestamp().plus(24.hours())),
        attendance_status: "none",
    })
    .await;

    assert!(
        duplicate.is_err(),
        "duplicate BIB 5101 within the same event must be rejected by UNIQUE(event_id, bib_number)"
    );

    Ok(())
}

#[laravel::test]
async fn organizer_login_succeeds_with_configured_password_and_rejects_wrong_password(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let organizer = User::first_where(User::email.eq("testrun202@gmail.com"))
        .await?
        .expect("seeded organizer");

    app.post("/login")
        .form([
            ("email", "testrun202@gmail.com"),
            ("password", "salah-password"),
        ])
        .await
        .assert_redirect()
        .assert_guest();

    let response = app
        .post("/login")
        .form([
            ("email", "testrun202@gmail.com"),
            ("password", "oktavian.10"),
        ])
        .await;

    response
        .assert_redirect_to("/me/profile")
        .assert_authenticated_as(&organizer);

    app.get("/me/profile")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile")
        .has_count("ownedEvents", 1)
        .first("ownedEvents", |ev| ev.equals("name", "TESTRUN2027").etc());

    Ok(())
}

#[laravel::test]
async fn ticket_detail_and_token_refresh_enforce_owner_isolation(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let oktavian = User::first_where(User::email.eq("demo.oktavianramadhani@melaju.run"))
        .await?
        .expect("seeded participant");
    let organizer = User::first_where(User::email.eq("testrun202@gmail.com"))
        .await?
        .expect("seeded organizer");

    let event = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("seeded testrun2027");
    let cat = EventCategory::first_where(
        EventCategory::event_id.eq(event.id) & EventCategory::code.eq("5K"),
    )
    .await?
    .expect("seeded 5K");

    let ticket = create!(Registration {
        event_id: event.id,
        category_id: cat.id,
        user_id: Some(oktavian.id),
        ticket_email: Some(oktavian.email.clone()),
        participant_display_name: "Oktavian Ramadhani",
        bib_number: Some("5101".to_owned()),
        status: "confirmed",
        payment_status: "free",
        rpc_status: "pending",
        rpc_token: Some(format!("mrpc_v1_owner_{}", str::random(20))),
        rpc_token_expires_at: Some(laravel::now().timestamp().plus(24.hours())),
        attendance_status: "none",
    })
    .await?;
    let old_token = ticket.rpc_token.clone();

    let detail_url = format!("/me/tickets/{}", ticket.id);
    let refresh_url = format!("/me/tickets/{}/refresh-token", ticket.id);

    // Guest is redirected to login page or receives 401 for JSON
    app.get(&detail_url).await.assert_redirect_to("/me/profile");
    app.get(&detail_url)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();

    // Another signed-in user receives 403 Forbidden
    app.get(&detail_url)
        .acting_as(&organizer)
        .await
        .assert_forbidden();

    app.post(&refresh_url)
        .acting_as(&organizer)
        .await
        .assert_forbidden();

    // Owner can view ticket and rotate rpc_token
    app.get(&detail_url)
        .acting_as(&oktavian)
        .await
        .assert_ok()
        .assert_inertia()
        .component("TicketDetail")
        .equals("ticket.bibNumber", "5101");

    app.post(&refresh_url)
        .header("Accept", "application/json")
        .acting_as(&oktavian)
        .await
        .assert_ok();

    let updated = Registration::find_or_fail(ticket.id).await?;
    assert_ne!(updated.rpc_token, old_token);

    Ok(())
}
