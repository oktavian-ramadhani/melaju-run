use std::path::PathBuf;

use app::actions::backups::{list_saved_backups, read_backup_bytes};
use app::models::{Event, Tenant, User};
use app::seeders;
use app::support::zip_archive::{ZipArchiveWriter, parse_zip};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;

struct FileCleanupGuard {
    paths: Vec<PathBuf>,
}

impl FileCleanupGuard {
    fn new() -> Self {
        Self { paths: Vec::new() }
    }

    fn track(&mut self, path: impl Into<PathBuf>) {
        self.paths.push(path.into());
    }
}

impl Drop for FileCleanupGuard {
    fn drop(&mut self) {
        for p in &self.paths {
            let _ = std::fs::remove_file(p);
        }
    }
}

#[laravel::test]
async fn cms_backup_requires_organizer_or_superadmin(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/cms/backup").await.assert_redirect();

    let participant = User::first_where(User::email.eq("demo.oktavianramadhani@melaju.run"))
        .await?
        .expect("seeded participant");
    app.get("/cms/backup")
        .acting_as(&participant)
        .await
        .assert_forbidden();

    let organizer = User::first_where(User::email.eq("testrun202@gmail.com"))
        .await?
        .expect("seeded organizer");
    app.get("/cms/backup")
        .acting_as(&organizer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("CmsBackup");

    Ok(())
}

#[laravel::test]
async fn full_backup_download_mutate_and_restore_roundtrip_restores_db_and_files(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let mut guard = FileCleanupGuard::new();
    let sample_cover = PathBuf::from("public/images/covers/_cms_test_cover_fixture.png");
    let sample_proof = PathBuf::from("storage/app/private/proofs/_cms_test_proof_fixture.bin");
    std::fs::create_dir_all(sample_cover.parent().expect("cover parent")).ok();
    std::fs::create_dir_all(sample_proof.parent().expect("proof parent")).ok();

    let expected_cover = b"\x89PNG\r\n\x1a\nCMS-COVER-FIXTURE";
    let expected_proof = b"CMS-PRIVATE-PROOF-FIXTURE-123";
    std::fs::write(&sample_cover, expected_cover).expect("write cover fixture");
    std::fs::write(&sample_proof, expected_proof).expect("write proof fixture");
    guard.track(&sample_cover);
    guard.track(&sample_proof);

    let organizer = User::first_where(User::email.eq("testrun202@gmail.com"))
        .await?
        .expect("seeded organizer");

    let before_names: Vec<String> = list_saved_backups()
        .await?
        .into_iter()
        .map(|b| b.filename)
        .collect();

    app.post("/cms/backups")
        .acting_as(&organizer)
        .form([
            ("include_database", "true"),
            ("include_public_images", "true"),
            ("include_storage_files", "true"),
            ("note", "Backup integrasi penuh"),
        ])
        .await
        .assert_redirect_to("/cms/backup")
        .assert_session_present("status");

    let after_backups = list_saved_backups().await?;
    let created = after_backups
        .iter()
        .find(|b| !before_names.contains(&b.filename))
        .expect("newly created backup item")
        .clone();
    guard.track(PathBuf::from("storage/app/private/backups").join(&created.filename));

    assert!(created.scope.include_database);
    assert!(created.scope.include_public_images);
    assert!(created.scope.include_storage_files);
    assert!(created.table_rows > 0);
    assert!(created.file_count >= 2);

    // Download archive through handler and validate standard PKZIP entries
    app.get(format!("/cms/backups/{}", created.filename))
        .acting_as(&organizer)
        .await
        .assert_ok()
        .assert_download(&created.filename);

    let archive_bytes = read_backup_bytes(&created.filename).await?;
    let entries = parse_zip(&archive_bytes).expect("downloaded archive must parse cleanly");
    assert!(entries.iter().any(|e| e.path == "manifest.json"));
    assert!(entries.iter().any(|e| e.path == "database/tables/events.json"));
    assert!(
        entries
            .iter()
            .any(|e| e.path == "files/public_images/covers/_cms_test_cover_fixture.png")
    );
    assert!(
        entries
            .iter()
            .any(|e| e.path == "files/storage_private/proofs/_cms_test_proof_fixture.bin")
    );

    // Mutate DB and delete/overwrite disk files
    let seeded_tenant = Tenant::query().first().await?.expect("tenant");
    let now = laravel::now().timestamp();
    let extra_event = create!(Event {
        tenant_id: seeded_tenant.id,
        slug: "temporary-event-before-restore",
        name: "Temporary Event",
        city: "Surakarta",
        venue: "Stadion",
        meeting_point: "Gerbang A",
        timezone: "Asia/Jakarta",
        status: "draft",
        is_featured: false,
        summary: "Temp",
        cover_variant: "cobalt-stride",
        accent_color: None,
        terrain: "road",
        atmosphere_color: None,
        cover_image_url: None,
        waiver_version: "v1",
        waiver_text: "Waiver",
        facilities_json: "[]",
        requirements_text: "Req",
        cancellation_policy: "Pol",
        faq_json: "[]",
        organizer_announcement: None,
        organizer_announcement_at: None,
        registration_opens_at: now,
        registration_closes_at: now,
        rpc_location: "Solo",
        rpc_address: "Solo",
        rpc_lat: None,
        rpc_lng: None,
        rpc_schedule_label: "Hari H-1",
        main_session_starts_at: now,
        closed_at: None,
        gallery_opens_at: None,
        route_summary: "5K",
        route_revision_label: "v1",
        route_published: false,
        route_geojson: None,
        qris_recipient_name: "Panitia",
        qris_payload: "",
        is_demo_data: false,
    })
    .await?;

    std::fs::remove_file(&sample_cover).expect("delete cover fixture");
    std::fs::write(&sample_proof, b"MUTATED").expect("mutate proof fixture");

    let pre_restore_existing: Vec<String> = list_saved_backups()
        .await?
        .into_iter()
        .map(|b| b.filename)
        .collect();

    // Restore from saved archive
    app.post(format!("/cms/backups/{}/restore", created.filename))
        .acting_as(&organizer)
        .form([
            ("confirm_text", "RESTORE"),
            ("restore_database", "true"),
            ("restore_public_images", "true"),
            ("restore_storage_files", "true"),
            ("replace_existing_files", "false"),
        ])
        .await
        .assert_redirect_to("/cms/backup")
        .assert_session_present("status");

    for b in list_saved_backups().await? {
        if !pre_restore_existing.contains(&b.filename) {
            guard.track(PathBuf::from("storage/app/private/backups").join(&b.filename));
        }
    }

    assert!(
        Event::find(extra_event.id).await?.is_none(),
        "temporary event created after backup should vanish on DB restore"
    );
    assert_eq!(
        std::fs::read(&sample_cover).expect("cover restored"),
        expected_cover
    );
    assert_eq!(
        std::fs::read(&sample_proof).expect("proof restored"),
        expected_proof
    );

    // Confirm PostgreSQL ID sequence was synchronized after restore
    let post_restore_event = create!(Event {
        tenant_id: seeded_tenant.id,
        slug: "post-restore-sequence-check",
        name: "Post Restore Check",
        city: "Surakarta",
        venue: "Stadion",
        meeting_point: "Gerbang B",
        timezone: "Asia/Jakarta",
        status: "draft",
        is_featured: false,
        summary: "Seq check",
        cover_variant: "cobalt-stride",
        accent_color: None,
        terrain: "road",
        atmosphere_color: None,
        cover_image_url: None,
        waiver_version: "v1",
        waiver_text: "Waiver",
        facilities_json: "[]",
        requirements_text: "Req",
        cancellation_policy: "Pol",
        faq_json: "[]",
        organizer_announcement: None,
        organizer_announcement_at: None,
        registration_opens_at: now,
        registration_closes_at: now,
        rpc_location: "Solo",
        rpc_address: "Solo",
        rpc_lat: None,
        rpc_lng: None,
        rpc_schedule_label: "Hari H-1",
        main_session_starts_at: now,
        closed_at: None,
        gallery_opens_at: None,
        route_summary: "5K",
        route_revision_label: "v1",
        route_published: false,
        route_geojson: None,
        qris_recipient_name: "Panitia",
        qris_payload: "",
        is_demo_data: false,
    })
    .await?;
    assert!(post_restore_event.id >= extra_event.id);

    // Test deleting archive endpoint
    app.delete(format!("/cms/backups/{}", created.filename))
        .acting_as(&organizer)
        .await
        .assert_redirect_to("/cms/backup")
        .assert_session_present("status");

    Ok(())
}

#[laravel::test]
async fn restore_rejects_corrupt_zip_and_wrong_confirmation_without_modifying_data(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let organizer = User::first_where(User::email.eq("testrun202@gmail.com"))
        .await?
        .expect("seeded organizer");

    let initial_events = Event::query().count().await?;

    let mut bad_writer = ZipArchiveWriter::new();
    bad_writer
        .add_file(
            "manifest.json",
            br#"{"format":"wrong","version":99,"createdAtTs":0,"createdAtLabel":"-","createdBy":"x","note":null,"scope":{"includeDatabase":true,"includePublicImages":false,"includeStorageFiles":false},"tables":[],"files":[],"totalRows":0,"totalFiles":0,"totalFileBytes":0}"#,
        )
        .expect("add bad manifest");
    let bad_zip = bad_writer.finish();

    app.post("/cms/backups/restore")
        .acting_as(&organizer)
        .attach("archive", Attachment::from_data(bad_zip.clone(), "bad.zip"))
        .form([
            ("confirm_text", "WRONG"),
            ("restore_database", "true"),
        ])
        .await
        .assert_redirect_to("/cms/backup")
        .assert_session_present("error");

    app.post("/cms/backups/restore")
        .acting_as(&organizer)
        .attach("archive", Attachment::from_data(bad_zip, "bad.zip"))
        .form([
            ("confirm_text", "RESTORE"),
            ("restore_database", "true"),
        ])
        .await
        .assert_redirect_to("/cms/backup")
        .assert_session_present("error");

    assert_eq!(Event::query().count().await?, initial_events);

    Ok(())
}
