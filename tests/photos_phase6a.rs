use app::config::photos::PhotosConfig;
use app::models::Event;
use app::seeders;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[test]
fn photos_config_flag_off_disables_all_modes_and_events() {
    let disabled_cfg = PhotosConfig {
        enabled: false,
        face_mode: "mock".to_owned(),
        bib_mode: "live".to_owned(),
        allow_browse: true,
        allow_download: true,
        event_scope: "*".to_owned(),
        max_query_bytes: 5_242_880,
        page_size: 24,
        retention_days: 30,
        face_model_version: "sim-v1".to_owned(),
        face_threshold: 0.38,
    };

    assert_eq!(disabled_cfg.effective_face_mode(), "off");
    assert_eq!(disabled_cfg.effective_bib_mode(), "off");
    assert!(!disabled_cfg.is_event_allowed("demo-solo-5k"));
    assert!(!disabled_cfg.is_simulation_active());
}

#[test]
fn photos_config_flag_on_respects_scope_and_mode_normalization() {
    let sim_cfg = PhotosConfig {
        enabled: true,
        face_mode: "MOCK".to_owned(),
        bib_mode: "mock".to_owned(),
        allow_browse: false,
        allow_download: true,
        event_scope: "demo-solo-5k,demo-kota-10k".to_owned(),
        max_query_bytes: 5_242_880,
        page_size: 24,
        retention_days: 30,
        face_model_version: "sim-v1".to_owned(),
        face_threshold: 0.38,
    };

    assert_eq!(sim_cfg.effective_face_mode(), "mock");
    assert_eq!(sim_cfg.effective_bib_mode(), "mock");
    assert!(sim_cfg.is_event_allowed("demo-solo-5k"));
    assert!(sim_cfg.is_event_allowed("demo-kota-10k"));
    assert!(!sim_cfg.is_event_allowed("merbabu-sky-trail-2027"));
    assert!(sim_cfg.is_simulation_active());
}

#[laravel::test]
async fn phase6a_photos_routes_and_static_guards_work(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/photos")
        .await
        .assert_ok()
        .assert_inertia()
        .component("PhotosIndex")
        .equals("isSimulation", true)
        .has_count("events", 3);

    app.get("/photos/demo-solo-5k")
        .await
        .assert_ok()
        .assert_inertia()
        .component("PhotosEvent")
        .equals("photoEvent.slug", "demo-solo-5k")
        .equals("capabilities.publishedPhotoCount", 5)
        .equals("capabilities.isSimulation", true);

    app.get("/photos/demo-solo-5k/selfie")
        .await
        .assert_ok()
        .assert_inertia()
        .component("PhotosSelfie")
        .equals("photoEvent.slug", "demo-solo-5k");

    app.get("/photos/demo-solo-5k/bib")
        .await
        .assert_ok()
        .assert_inertia()
        .component("PhotosBib")
        .equals("photoEvent.slug", "demo-solo-5k");

    app.get("/photos/demo-solo-5k/results")
        .await
        .assert_ok()
        .assert_inertia()
        .component("PhotosResults")
        .equals("photoEvent.slug", "demo-solo-5k");

    app.get("/photos/demo-solo-5k/p01")
        .await
        .assert_ok()
        .assert_inertia()
        .component("PhotosDetail")
        .equals("photoEvent.slug", "demo-solo-5k")
        .equals("photoId", "p01");

    Ok(())
}

#[laravel::test]
async fn phase6a_enforces_event_isolation_and_draft_exclusion(
    app: Application,
) -> laravel::Result<()> {
    // Unknown event
    app.get("/photos/event-fiktif-tidak-ada").await.assert_not_found();

    // Unpublished event cannot open search pages
    app.get("/photos/merbabu-sky-trail-2027").await.assert_not_found();

    // Draft photo p06 and cross-event photo p07 must return 404 under demo-solo-5k
    app.get("/photos/demo-solo-5k/p06").await.assert_not_found();
    app.get("/photos/demo-solo-5k/p07").await.assert_not_found();

    // p07 is valid under demo-kota-10k
    app.get("/photos/demo-kota-10k/p07")
        .await
        .assert_ok()
        .assert_inertia()
        .component("PhotosDetail")
        .equals("photoEvent.slug", "demo-kota-10k")
        .equals("photoId", "p07");

    Ok(())
}

#[laravel::test]
async fn phase6a_api_capabilities_contract_and_mock_upload_guard(
    app: Application,
) -> laravel::Result<()> {
    let cap_res = app.get("/api/events/demo-solo-5k/photos/capabilities").await;
    cap_res.assert_ok();
    cap_res.assert_header("cache-control", "private, no-store");
    cap_res.assert_json(json!({
        "eventId": "demo-solo-5k",
        "enabled": true,
        "faceSearch": {
            "enabled": true,
            "mode": "mock",
            "maxFileBytes": 5242880,
            "allowedMime": ["image/jpeg", "image/png", "image/webp"]
        },
        "bibSearch": {
            "enabled": true,
            "mode": "mock",
            "formatHint": "0042 atau A-0042"
        },
        "allowBrowse": false,
        "allowDownload": true,
        "publishedPhotoCount": 5,
        "indexingStatus": "ready",
        "retentionDays": 30,
        "modelVersion": "sim-v1",
        "isSimulation": true
    }));

    // Mock mode must never accept server-side selfie uploads
    app.post("/api/events/demo-solo-5k/photos/search/face")
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn phase6a_event_detail_exposes_photos_entry_without_breaking_tickets(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let testrun = Event::first_where(Event::slug.eq("testrun2027"))
        .await?
        .expect("seeded testrun2027");
    let now = laravel::now().timestamp();
    create!(Event {
        tenant_id: testrun.tenant_id,
        slug: "merbabu-sky-trail-2027",
        name: "Merbabu Sky Trail 2027",
        city: "Boyolali",
        venue: "Basecamp Selo",
        meeting_point: "Balai Desa",
        status: "published",
        terrain: "trail",
        summary: "Event sementara untuk verifikasi galeri foto belum tersedia.",
        registration_opens_at: now.minus(1.days()),
        registration_closes_at: now.plus(10.days()),
        rpc_location: "Balai Desa Selo",
        rpc_schedule_label: "Sabtu 13:00",
        main_session_starts_at: now.plus(20.days()),
        route_summary: "Trail 15K",
        route_revision_label: "Rev 1",
    })
    .await?;

    app.get("/event/testrun2027")
        .await
        .assert_ok()
        .assert_inertia()
        .component("EventDetail")
        .equals("photosEntry.enabled", true)
        .equals("photosEntry.available", true)
        .equals("photosEntry.href", "/photos/demo-kota-10k");

    app.get("/event/merbabu-sky-trail-2027")
        .await
        .assert_ok()
        .assert_inertia()
        .component("EventDetail")
        .equals("photosEntry.enabled", true)
        .equals("photosEntry.available", false);

    // Regression checks on existing tickets and registration flow
    app.get("/tiket")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tickets");

    app.get("/event/testrun2027/daftar")
        .await
        .assert_ok()
        .assert_inertia()
        .component("EventRegister");

    Ok(())
}
