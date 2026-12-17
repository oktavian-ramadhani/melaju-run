use app::models::{Event, EventCategory, Registration, SavedEvent, Tenant, User};
use app::seeders;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn onboarding_welcome_intro_and_direct_event_link_work(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    // First-time visitor hits / and sees Welcome
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");

    // Deep link to event detail bypasses Welcome/Intro
    app.get("/event/testrun2027")
        .await
        .assert_ok()
        .assert_inertia()
        .component("EventDetail")
        .equals("event.slug", "testrun2027");

    // Completing Intro sets seen-welcome cookie and redirects to /preferensi by default
    let intro_done = app.post("/intro/selesai").form([("next", "/home")]).await;
    intro_done.assert_redirect_to("/home");

    app.get("/")
        .with_cookies_from(&intro_done)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home");

    Ok(())
}

#[laravel::test]
async fn explore_filters_cover_terrain_price_distance_status_and_search(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let organizer = User::first_where(User::email.eq("testrun202@gmail.com"))
        .await?
        .expect("seeded organizer");
    let trail_tenant = create!(Tenant {
        owner_user_id: organizer.id,
        name: "Boyolali Trail Co.",
        slug: "boyolali-trail-co",
        contact_email: "trail@boyolali.example.test",
    })
    .await?;
    let now = laravel::now().timestamp();
    let trail_ev = create!(Event {
        tenant_id: trail_tenant.id,
        slug: "ephemeral-trail-test",
        name: "Ephemeral Trail Test",
        city: "Boyolali",
        venue: "Basecamp Selo",
        meeting_point: "Balai Desa",
        status: "published",
        terrain: "trail",
        cover_image_url: None,
        summary: "Event trail sementara untuk pengujian filter.",
        registration_opens_at: now.minus(1.days()),
        registration_closes_at: now.plus(10.days()),
        rpc_location: "Balai Desa Selo",
        rpc_schedule_label: "Sabtu 13:00",
        main_session_starts_at: now.plus(20.days()),
        route_summary: "Trail 15K",
        route_revision_label: "Rev 1",
    })
    .await?;
    create!(EventCategory {
        event_id: trail_ev.id,
        code: "15K",
        name: "15K Trail",
        price_idr: 250_000,
        capacity: 100,
        flag_off_label: "06:00 WIB",
    })
    .await?;

    app.get("/jelajah?terrain=trail")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Explore")
        .has_count("events", 1)
        .first("events", |ev| {
            ev.equals("slug", "ephemeral-trail-test")
                .equals("coverImageUrl", serde_json::Value::Null)
                .etc()
        });

    app.get("/jelajah?price=free&q=TESTRUN2027")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Explore")
        .has_count("events", 1)
        .first("events", |ev| ev.equals("slug", "testrun2027").etc());

    app.get("/jelajah?q=Bandung&status=open")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Explore")
        .has_count("events", 1)
        .first("events", |ev| ev.equals("slug", "testrun2027").etc());

    Ok(())
}

#[laravel::test]
async fn bookmarks_require_login_for_guests_and_toggle_for_users(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let testrun = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("seeded testrun2027");
    let oktavian = User::first_where(User::email.eq("demo.oktavianramadhani@melaju.run"))
        .await?
        .expect("seeded oktavian");

    let save_url = format!("/me/saved/{}", testrun.id);
    app.post(&save_url)
        .await
        .assert_redirect_to("/masuk?next=/jelajah");

    let initial_saved = SavedEvent::query()
        .filter(SavedEvent::user_id.eq(oktavian.id) & SavedEvent::event_id.eq(testrun.id))
        .count()
        .await?;

    app.post(&save_url)
        .acting_as(&oktavian)
        .await
        .assert_redirect();

    let after_first_toggle = SavedEvent::query()
        .filter(SavedEvent::user_id.eq(oktavian.id) & SavedEvent::event_id.eq(testrun.id))
        .count()
        .await?;
    assert_eq!(after_first_toggle, if initial_saved == 0 { 1 } else { 0 });

    app.post(&save_url)
        .acting_as(&oktavian)
        .await
        .assert_redirect();

    let after_second_toggle = SavedEvent::query()
        .filter(SavedEvent::user_id.eq(oktavian.id) & SavedEvent::event_id.eq(testrun.id))
        .count()
        .await?;
    assert_eq!(after_second_toggle, initial_saved);

    Ok(())
}

#[laravel::test]
async fn checkout_stores_bib_name_waiver_version_and_itemized_totals(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let testrun = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("seeded testrun2027");
    let cat_paid = EventCategory::first_where(
        EventCategory::event_id.eq(testrun.id) & EventCategory::code.eq("10K"),
    )
    .await?
    .expect("seeded 10K category");

    let resp = app
        .post("/event/testrun2027/registrations")
        .form([
            ("category_id", cat_paid.id.to_string().as_str()),
            ("participant_name", "Bima Santoso"),
            ("bib_display_name", "BIMA-BANDUNG"),
            ("ticket_email", "bima.santoso@example.test"),
            ("participant_phone", "081234567890"),
            ("jersey_size", "L"),
            ("consent", "true"),
            ("waiver_version", testrun.waiver_version.as_str()),
            ("idempotency_key", "idem-v1-checkout-test-001"),
        ])
        .await;

    resp.assert_redirect();

    let reg = Registration::first_where(Registration::ticket_email.eq("bima.santoso@example.test"))
        .await?
        .expect("created registration");

    assert_eq!(reg.bib_display_name.as_deref(), Some("BIMA-BANDUNG"));
    assert_eq!(reg.waiver_version.as_deref(), Some(testrun.waiver_version.as_str()));
    assert!(reg.waiver_accepted_at.is_some());
    assert_eq!(reg.subtotal_idr, 175_000);
    assert_eq!(reg.fee_idr, 5_000);
    assert_eq!(reg.total_idr, 180_000);

    Ok(())
}

#[laravel::test]
async fn profile_edit_does_not_overwrite_issued_tickets_and_settings_persist(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let oktavian = User::first_where(User::email.eq("demo.oktavianramadhani@melaju.run"))
        .await?
        .expect("seeded oktavian");

    let event = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("seeded testrun2027");
    let cat = EventCategory::first_where(
        EventCategory::event_id.eq(event.id) & EventCategory::code.eq("5K"),
    )
    .await?
    .expect("seeded 5K");

    let ticket_before = create!(Registration {
        event_id: event.id,
        category_id: cat.id,
        user_id: Some(oktavian.id),
        ticket_email: Some(oktavian.email.clone()),
        participant_display_name: "Oktavian Ramadhani",
        bib_number: Some("5102".to_owned()),
        status: "confirmed",
        payment_status: "free",
        rpc_status: "pending",
        rpc_token: Some(format!("mrpc_v1_edit_{}", str::random(20))),
        rpc_token_expires_at: Some(laravel::now().timestamp().plus(24.hours())),
        attendance_status: "none",
    })
    .await?;

    app.post("/profil/edit")
        .acting_as(&oktavian)
        .form([
            ("display_name", "Oktavian Runner Baru"),
            ("city", "Yogyakarta"),
            ("phone", "08190001122"),
            ("running_type", "Pace Runner"),
            ("favorite_distance", "10K"),
            ("runner_bio", "Latihan pagi santai mengejar PB baru."),
        ])
        .await
        .assert_redirect_to("/profil");

    let updated_oktavian = User::find_or_fail(oktavian.id).await?;
    assert_eq!(updated_oktavian.display_name.as_deref(), Some("Oktavian Runner Baru"));
    assert_eq!(updated_oktavian.city.as_deref(), Some("Yogyakarta"));
    assert_eq!(updated_oktavian.running_type.as_deref(), Some("Pace Runner"));
    assert_eq!(
        updated_oktavian.runner_bio.as_deref(),
        Some("Latihan pagi santai mengejar PB baru.")
    );
    assert_eq!(
        updated_oktavian.parsed_distances().first().map(String::as_str),
        Some("10K")
    );

    // Existing issued ticket preserves original name
    let ticket_after = Registration::find_or_fail(ticket_before.id).await?;
    assert_eq!(
        ticket_after.participant_display_name,
        ticket_before.participant_display_name
    );

    // Settings update accessibility & notification flags
    app.post("/pengaturan")
        .acting_as(&updated_oktavian)
        .form([
            ("pref_reduce_motion", "true"),
            ("pref_reduce_transparency", "true"),
            ("notif_event_updates", "true"),
            ("notif_reminders", "false"),
            ("notif_rpc", "true"),
            ("notif_results", "true"),
            ("notif_promo", "false"),
        ])
        .await
        .assert_redirect();

    let after_settings = User::find_or_fail(oktavian.id).await?;
    assert!(after_settings.pref_reduce_motion);
    assert!(after_settings.pref_reduce_transparency);
    assert!(!after_settings.notif_reminders);

    // Recover password endpoint responds neutrally
    app.post("/pulihkan")
        .form([("email", "tidak-pernah-ada@example.test")])
        .await
        .assert_redirect();

    // Notifications render cleanly for signed-in user
    app.get("/kabar")
        .acting_as(&after_settings)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Notifications")
        .equals("isGuest", false);

    // Profile stats are honest (0 finishes -> "-" officialDistanceLabel & 0 medals)
    app.get("/profil")
        .acting_as(&after_settings)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile")
        .equals("stats.hasVerifiedResults", false)
        .equals("stats.officialDistanceLabel", "-")
        .has_count("medals", 0);

    Ok(())
}

#[laravel::test]
async fn preferences_and_account_deletion_preserve_tickets_anonymously(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    // Guest onboarding preferences persist cleanly
    let pref_resp = app
        .post("/preferensi")
        .form([
            ("city", "Surakarta"),
            ("terrain", "road"),
            ("next", "/home"),
        ])
        .await;
    pref_resp.assert_redirect_to("/home");

    // Register a disposable user, buy a free ticket, then delete account
    let reg_user_resp = app
        .post("/register")
        .form([
            ("name", "Akun Uji Hapus"),
            ("email", "hapus.akun@example.test"),
            ("password", "sandi12345"),
            ("promo_opt_in", "false"),
        ])
        .await;
    reg_user_resp.assert_redirect_to("/preferensi");

    let created_user = User::first_where(User::email.eq("hapus.akun@example.test"))
        .await?
        .expect("newly registered user");

    let testrun = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("seeded testrun");
    let cat_5k = EventCategory::first_where(
        EventCategory::event_id.eq(testrun.id) & EventCategory::code.eq("5K"),
    )
    .await?
    .expect("seeded 5K");

    app.post("/event/testrun2027/registrations")
        .with_cookies_from(&reg_user_resp)
        .form([
            ("category_id", cat_5k.id.to_string().as_str()),
            ("participant_name", "Akun Uji Hapus"),
            ("ticket_email", "hapus.akun@example.test"),
            ("consent", "true"),
            ("idempotency_key", "idem-delete-account-preserve-ticket-1"),
        ])
        .await
        .assert_redirect();

    let ticket = Registration::first_where(Registration::user_id.eq(created_user.id))
        .await?
        .expect("ticket bound to created user");

    app.post("/pengaturan/hapus-akun")
        .with_cookies_from(&reg_user_resp)
        .form([
            ("current_password", "sandi12345"),
            ("confirm_delete", "true"),
        ])
        .await
        .assert_redirect_to("/welcome");

    assert!(
        User::find(created_user.id).await?.is_none(),
        "user row should be removed after account deletion"
    );
    let preserved_ticket = Registration::find_or_fail(ticket.id).await?;
    assert!(
        preserved_ticket.user_id.is_none(),
        "confirmed ticket should be unlinked (user_id = NULL) rather than deleted"
    );

    Ok(())
}

#[laravel::test]
async fn dev_brand_motion_preview_respects_demo_config(app: Application) -> laravel::Result<()> {
    let demo_enabled = laravel::config()
        .section::<app::config::demo::DemoConfig>()
        .login_enabled;

    let resp = app.get("/dev/brand-motion").await;
    if demo_enabled {
        resp.assert_ok().assert_inertia().component("DevBrandMotion");
    } else {
        resp.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn auth_pages_expose_event_and_ticket_context_without_breaking_redirects(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/masuk?next=/event/testrun2027/daftar?category=5K")
        .await
        .assert_ok()
        .assert_inertia()
        .component("AuthLogin")
        .equals("contextKind", "event")
        .equals("contextEventName", "TESTRUN2027");

    app.get("/masuk?next=/tiket")
        .await
        .assert_ok()
        .assert_inertia()
        .component("AuthLogin")
        .equals("contextKind", "tickets");

    app.get("/daftar?next=/event/testrun2027/daftar")
        .await
        .assert_ok()
        .assert_inertia()
        .component("AuthRegister")
        .equals("contextKind", "event")
        .equals("contextEventName", "TESTRUN2027");

    app.get("/pulihkan")
        .await
        .assert_ok()
        .assert_inertia()
        .component("AuthRecover");

    Ok(())
}
