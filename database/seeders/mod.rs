use crate::config::demo::DemoConfig;
use crate::models::{Event, EventCategory, Tenant, User};
use laravel::db;
use laravel::db::seeder;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde_json::json;

#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let cfg = laravel::config();
    let demo_cfg = cfg.section::<DemoConfig>();
    let organizer_password = demo_cfg.seed_testrun_password.as_str();

    let organizer = upsert_user(
        "Penyelenggara TESTRUN2027",
        "testrun202@gmail.com",
        "organizer",
        organizer_password,
        Some("Bandung"),
        now,
    )
    .await?;

    let oktavian = upsert_user(
        "Oktavian Ramadhani",
        "demo.oktavianramadhani@melaju.run",
        "participant",
        organizer_password,
        Some("Surakarta"),
        now,
    )
    .await?;

    let testrun_tenant = upsert_tenant(
        organizer.id,
        "TESTRUN Bandung",
        "testrun-bandung",
        "testrun202@gmail.com",
        "+6281122334455",
    )
    .await?;

    let default_waiver = "Saya menyatakan dalam kondisi sehat jasmani untuk mengikuti acara lari ini, mematuhi seluruh instruksi marshal di lintasan, dan membebaskan panitia dari risiko pribadi di luar ketentuan keselamatan lomba.";

    let testrun_geojson = json!({
        "type": "FeatureCollection",
        "features": [
            {
                "type": "Feature",
                "properties": { "kind": "route", "name": "Rute Resmi 5K & 10K TESTRUN2027" },
                "geometry": {
                    "type": "LineString",
                    "coordinates": [
                        [107.4728, -6.8548],
                        [107.4765, -6.8532],
                        [107.4810, -6.8551],
                        [107.4832, -6.8594],
                        [107.4794, -6.8626],
                        [107.4741, -6.8610],
                        [107.4718, -6.8576],
                        [107.4728, -6.8548]
                    ]
                }
            },
            {
                "type": "Feature",
                "properties": {
                    "kind": "start",
                    "code": "START",
                    "label": "Garis Start Gerbang Utara",
                    "note": "Flag-off 5K pukul 05:45 WIB, 10K pukul 05:30 WIB"
                },
                "geometry": { "type": "Point", "coordinates": [107.4728, -6.8548] }
            },
            {
                "type": "Feature",
                "properties": {
                    "kind": "water_station",
                    "code": "WS 1",
                    "label": "Water Station 1 KM 2.5",
                    "note": "Air mineral dan isotonik dingin"
                },
                "geometry": { "type": "Point", "coordinates": [107.4810, -6.8551] }
            },
            {
                "type": "Feature",
                "properties": {
                    "kind": "water_station",
                    "code": "WS 2",
                    "label": "Water Station 2 KM 6.5",
                    "note": "Pos air + tim medis lapangan"
                },
                "geometry": { "type": "Point", "coordinates": [107.4794, -6.8626] }
            },
            {
                "type": "Feature",
                "properties": {
                    "kind": "finish",
                    "code": "FINIS",
                    "label": "Garis Finis Boulevard KBP",
                    "note": "Area medali penamat dan pendinginan"
                },
                "geometry": { "type": "Point", "coordinates": [107.4718, -6.8576] }
            },
            {
                "type": "Feature",
                "properties": {
                    "kind": "rpc",
                    "code": "RPC",
                    "label": "Tenda Race Pack Bale Pare",
                    "note": "Bawa QR pengambilan race pack dan identitas"
                },
                "geometry": { "type": "Point", "coordinates": [107.4736, -6.8539] }
            }
        ]
    })
    .to_string();

    let testrun_event = upsert_event(EventSeed {
        tenant_id: testrun_tenant.id,
        slug: "testrun2027",
        name: "TESTRUN2027",
        city: "Bandung",
        venue: "Kota Baru Parahyangan, Kab. Bandung Barat",
        meeting_point: "Gerbang Taman Kota Parahyangan",
        timezone: "Asia/Jakarta",
        status: "published",
        is_featured: true,
        summary: "Lari pagi jalan raya berloop datar mengelilingi kawasan hijau Parahyangan dengan pacers komunitas dan check-in QR instan.",
        cover_variant: "cobalt-stride",
        accent_color: Some("#FF5365"),
        terrain: "road",
        atmosphere_color: Some("#FF5365"),
        cover_image_url: Some("/images/covers/testrun2027.jpg"),
        waiver_version: "v1.0-2027",
        waiver_text: default_waiver,
        facilities_json: json!(["Nomor BIB chip timing", "Jersey dry-fit resmi", "Medali penamat", "Water station & buah segar", "Dokumentasi foto rute"]).to_string(),
        requirements_text: "Usia minimal 15 tahun. Wajib membawa kartu identitas asli dan QR pengambilan race pack saat RPC.",
        cancellation_policy: "Pendaftaran yang sudah terkonfirmasi tidak dapat dibatalkan, namun perubahan ukuran jersey bisa diajukan H-7 sebelum RPC.",
        faq_json: json!([
            {"q": "Apakah pengambilan race pack bisa diwakilkan?", "a": "Bisa dengan surat kuasa bertanda tangan, fotokopi identitas peserta, dan QR pengambilan race pack."},
            {"q": "Apakah tersedia tempat penitipan tas?", "a": "Tersedia tenda drop bag di dekat Gerbang Utara mulai pukul 04:45 WIB."}
        ]).to_string(),
        organizer_announcement: None,
        organizer_announcement_at: None,
        registration_opens_at: now.minus(2.days()),
        registration_closes_at: now.plus(14.days()),
        rpc_location: "Tenda Race Pack Bale Pare, Kota Baru Parahyangan",
        rpc_schedule_label: "Sabtu, 13 Feb 2027 · 10:00 - 19:00 WIB",
        rpc_address: "Jl. Parahyangan Raya Kav. 1, Cipeundeuy, Padalarang, Kab. Bandung Barat",
        rpc_lat: Some(-6.8539),
        rpc_lng: Some(107.4736),
        main_session_starts_at: now.plus(5.days()),
        closed_at: None,
        gallery_opens_at: Some(now.plus(5.days())),
        route_summary: "Loop 5K satu putaran penuh melewati Boulevard Selatan dengan elevasi ramah pemula (+28 m). Kategori 10K menempuh dua putaran dengan 2 water station.",
        route_revision_label: "Rev 2.1 · Disetujui",
        route_published: true,
        route_geojson: Some(testrun_geojson),
        qris_recipient_name: "Panitia TESTRUN2027 Bandung",
        qris_payload: "QRIS-MELAJU-TESTRUN2027-001",
        is_demo_data: false,
    })
    .await?;

    let _testrun_5k = upsert_category(CategorySeed {
        event_id: testrun_event.id,
        code: "5K",
        name: "5K Fun Run",
        price_idr: 0,
        fee_idr: 0,
        distance_meters: 5000,
        cutoff_minutes: 60,
        capacity: 300,
        confirmed_count: 1,
        active_reserved_count: 0,
        flag_off_label: "05:45 WIB",
        sort_order: 1,
    })
    .await?;

    let _testrun_10k = upsert_category(CategorySeed {
        event_id: testrun_event.id,
        code: "10K",
        name: "10K Challenge",
        price_idr: 175_000,
        fee_idr: 5_000,
        distance_meters: 10000,
        cutoff_minutes: 110,
        capacity: 150,
        confirmed_count: 0,
        active_reserved_count: 0,
        flag_off_label: "05:30 WIB",
        sort_order: 2,
    })
    .await?;

    let surakarta_organizer = upsert_user(
        "Panitia Surakarta Melaju",
        "panitia.surakarta@melaju.run",
        "organizer",
        organizer_password,
        Some("Surakarta"),
        now,
    )
    .await?;

    let surakarta_tenant = upsert_tenant(
        surakarta_organizer.id,
        "Surakarta Melaju",
        "surakarta-melaju",
        "panitia.surakarta@melaju.run",
        "+6281227705000",
    )
    .await?;

    let surakarta_geojson = json!({
        "type": "FeatureCollection",
        "features": [
            {
                "type": "Feature",
                "properties": { "kind": "route", "name": "Rute Resmi 5K Surakarta Melaju" },
                "geometry": {
                    "type": "LineString",
                    "coordinates": [
                        [110.8282, -7.5706],
                        [110.8235, -7.5692],
                        [110.8180, -7.5678],
                        [110.8188, -7.5646],
                        [110.8256, -7.5656],
                        [110.8304, -7.5682],
                        [110.8282, -7.5706]
                    ]
                }
            },
            {
                "type": "Feature",
                "properties": {
                    "kind": "start",
                    "code": "START",
                    "label": "Garis Start Gladag Slamet Riyadi",
                    "note": "Flag-off 5K pukul 05:30 WIB"
                },
                "geometry": { "type": "Point", "coordinates": [110.8282, -7.5706] }
            },
            {
                "type": "Feature",
                "properties": {
                    "kind": "water_station",
                    "code": "WS 1",
                    "label": "Water Station Sriwedari KM 2.5",
                    "note": "Air mineral, isotonik, dan buah segar"
                },
                "geometry": { "type": "Point", "coordinates": [110.8180, -7.5678] }
            },
            {
                "type": "Feature",
                "properties": {
                    "kind": "finish",
                    "code": "FINIS",
                    "label": "Garis Finis Balai Kota Surakarta",
                    "note": "Area medali penamat, foto finisher, dan pendinginan"
                },
                "geometry": { "type": "Point", "coordinates": [110.8295, -7.5688] }
            },
            {
                "type": "Feature",
                "properties": {
                    "kind": "rpc",
                    "code": "RPC",
                    "label": "Pendapi Gedhe Balai Kota Surakarta",
                    "note": "Bawa QR pengambilan race pack dan kartu identitas"
                },
                "geometry": { "type": "Point", "coordinates": [110.8295, -7.5688] }
            }
        ]
    })
    .to_string();

    // 31 Desember 2026 05:30 WIB (UTC+7)
    let surakarta_start: Timestamp = "2026-12-30T22:30:00Z"
        .parse()
        .unwrap_or_else(|_| now.plus(14.days()));

    let surakarta_event = upsert_event(EventSeed {
        tenant_id: surakarta_tenant.id,
        slug: "surakarta-melaju-2026",
        name: "Surakarta Melaju",
        city: "Surakarta",
        venue: "Balai Kota Surakarta - Koridor Slamet Riyadi",
        meeting_point: "Pendapi Gedhe Balai Kota Surakarta",
        timezone: "Asia/Jakarta",
        status: "published",
        is_featured: true,
        summary: "Lari akhir tahun 5K menyusuri koridor budaya Slamet Riyadi dan kawasan pusaka Keraton Surakarta menuju 2027.",
        cover_variant: "surakarta-heritage",
        accent_color: Some("#8B2635"),
        terrain: "road",
        atmosphere_color: Some("#8B2635"),
        cover_image_url: Some("/images/covers/surakarta-melaju.jpg"),
        waiver_version: "v1.0-surakarta-2026",
        waiver_text: default_waiver,
        facilities_json: json!([
            "Jersey edisi khusus Surakarta Melaju",
            "Nomor BIB kategori 5K",
            "Medali penamat",
            "Refreshment & water station koridor kota",
            "Dokumentasi foto pelari"
        ])
        .to_string(),
        requirements_text: "Kategori tunggal 5K untuk usia minimal 13 tahun. Wajib membawa kartu identitas asli dan QR pengambilan race pack saat RPC.",
        cancellation_policy: "Pendaftaran yang sudah terkonfirmasi tidak dapat dibatalkan, namun penyesuaian ukuran jersey dilayani hingga H-5 sebelum RPC.",
        faq_json: json!([
            {"q": "Apakah hanya tersedia kategori 5K?", "a": "Ya, Surakarta Melaju edisi 31 Desember hadir khusus dengan satu kategori jarak 5K agar seluruh komunitas bisa berlari bersama."},
            {"q": "Di mana lokasi pengambilan race pack?", "a": "Pengambilan race pack dilayani di Pendapi Gedhe Balai Kota Surakarta sehari sebelum lomba."}
        ])
        .to_string(),
        organizer_announcement: Some("Pendaftaran 5K edisi tutup tahun Surakarta dibuka. Amankan slotmu sebelum kuota penuh."),
        organizer_announcement_at: Some(now.minus(1.days())),
        registration_opens_at: now.minus(2.days()),
        registration_closes_at: now.plus(12.days()),
        rpc_location: "Pendapi Gedhe Balai Kota Surakarta",
        rpc_schedule_label: "Rabu, 30 Des 2026 · 10:00 - 20:00 WIB",
        rpc_address: "Jl. Jenderal Sudirman No. 2, Kp. Baru, Kec. Ps. Kliwon, Kota Surakarta",
        rpc_lat: Some(-7.5688),
        rpc_lng: Some(110.8295),
        main_session_starts_at: surakarta_start,
        closed_at: None,
        gallery_opens_at: Some(surakarta_start),
        route_summary: "Rute datar 5K satu putaran melewati Jalan Slamet Riyadi, Sriwedari, dan finis di pelataran Balai Kota Surakarta.",
        route_revision_label: "Rev 1.0 · Disetujui",
        route_published: true,
        route_geojson: Some(surakarta_geojson),
        qris_recipient_name: "Panitia Surakarta Melaju",
        qris_payload: "QRIS-MELAJU-SURAKARTA-2026-001",
        is_demo_data: false,
    })
    .await?;

    let _surakarta_5k = upsert_category(CategorySeed {
        event_id: surakarta_event.id,
        code: "5K",
        name: "5K Surakarta Melaju",
        price_idr: 150_000,
        fee_idr: 5_000,
        distance_meters: 5000,
        cutoff_minutes: 60,
        capacity: 500,
        confirmed_count: 0,
        active_reserved_count: 0,
        flag_off_label: "05:30 WIB",
        sort_order: 1,
    })
    .await?;

    // Remove legacy demo events, tenants, and organizers while keeping active events.
    db::query!(
        "DELETE FROM participant_notifications
         WHERE source_label = 'Lari Pagi Solo'
            OR target_url LIKE '%solo-pagi%'"
    )
    .delete()
    .await?;

    db::query!("DELETE FROM events WHERE slug NOT IN ('testrun2027', 'surakarta-melaju-2026')")
        .delete()
        .await?;

    db::query!("DELETE FROM tenants WHERE slug IN ('lari-pagi-solo', 'merbabu-trail-co')")
        .delete()
        .await?;

    db::query!(
        "DELETE FROM users
         WHERE email IN ('panitia.solo@demo.melaju.run', 'merbabu.trail@demo.melaju.run')"
    )
    .delete()
    .await?;

    // Keep seeded standard account free of pre-filled registrations so Riwayat pendaftaran starts empty.
    db::query!(
        "DELETE FROM registrations
         WHERE user_id = {oktavian.id}
           AND bib_number = '5101'
           AND rpc_token IN (
               'RPC-TESTRUN-5101-OKTAVIAN',
               'RPC-SOLO-5101-OKTAVIAN',
               'RPC-TESTRUN-5101-DIRA',
               'RPC-SOLO-5101-DIRA'
           )"
    )
    .delete()
    .await?;

    let existing_notifs = db::query!(
        "SELECT COUNT(*) FROM participant_notifications WHERE user_id = {oktavian.id}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    if existing_notifs == 0 {
        let earlier_ts = now.minus(2.days());

        db::query!(
            "INSERT INTO participant_notifications
                (user_id, event_id, source_label, title, body, target_url, created_at)
             VALUES
                ({oktavian.id}, {testrun_event.id}, 'TESTRUN Bandung', 'Jadwal pengambilan race pack',
                 'Pengambilan race pack dibuka Sabtu 10.00 sampai 19.00 WIB di Bale Pare. Siapkan QR tiketmu.',
                 '/tiket', {earlier_ts})"
        )
        .insert()
        .await?;
    }

    Ok(())
}

async fn upsert_user(
    name: &str,
    email: &str,
    role: &str,
    plain_password: &str,
    city: Option<&str>,
    now: Timestamp,
) -> laravel::Result<User> {
    if let Some(mut existing) = User::first_where(User::email.eq(email)).await? {
        let needs_identity_sync = existing.name != name
            || existing.display_name.as_deref() != Some(name)
            || (existing.city.is_none() && city.is_some());
        if needs_identity_sync {
            let next_city = existing.city.clone().or_else(|| city.map(str::to_owned));
            update!(existing {
                name: name.to_owned(),
                city: next_city,
                display_name: Some(name.to_owned()),
            })
            .await?;
        }
        return Ok(existing);
    }

    create!(User {
        name,
        email,
        role,
        display_name: Some(name.to_owned()),
        city: city.map(str::to_owned),
        email_verified_at: now,
        password: plain_password,
    })
    .await
}

async fn upsert_tenant(
    owner_user_id: i64,
    name: &str,
    slug: &str,
    contact_email: &str,
    contact_phone: &str,
) -> laravel::Result<Tenant> {
    if let Some(existing) = Tenant::first_where(Tenant::slug.eq(slug)).await? {
        return Ok(existing);
    }

    create!(Tenant {
        owner_user_id,
        name,
        slug,
        contact_email,
        contact_phone: Some(contact_phone.to_owned()),
    })
    .await
}

struct EventSeed<'a> {
    tenant_id: i64,
    slug: &'a str,
    name: &'a str,
    city: &'a str,
    venue: &'a str,
    meeting_point: &'a str,
    timezone: &'a str,
    status: &'a str,
    is_featured: bool,
    summary: &'a str,
    cover_variant: &'a str,
    accent_color: Option<&'a str>,
    terrain: &'a str,
    atmosphere_color: Option<&'a str>,
    cover_image_url: Option<&'a str>,
    waiver_version: &'a str,
    waiver_text: &'a str,
    facilities_json: String,
    requirements_text: &'a str,
    cancellation_policy: &'a str,
    faq_json: String,
    organizer_announcement: Option<&'a str>,
    organizer_announcement_at: Option<Timestamp>,
    registration_opens_at: Timestamp,
    registration_closes_at: Timestamp,
    rpc_location: &'a str,
    rpc_schedule_label: &'a str,
    rpc_address: &'a str,
    rpc_lat: Option<f64>,
    rpc_lng: Option<f64>,
    main_session_starts_at: Timestamp,
    closed_at: Option<Timestamp>,
    gallery_opens_at: Option<Timestamp>,
    route_summary: &'a str,
    route_revision_label: &'a str,
    route_published: bool,
    route_geojson: Option<String>,
    qris_recipient_name: &'a str,
    qris_payload: &'a str,
    is_demo_data: bool,
}

async fn upsert_event(seed: EventSeed<'_>) -> laravel::Result<Event> {
    if let Some(mut existing) = Event::first_where(Event::slug.eq(seed.slug)).await? {
        update!(existing {
            name: seed.name,
            city: seed.city,
            terrain: seed.terrain,
            atmosphere_color: seed.atmosphere_color.map(str::to_owned),
            cover_image_url: seed.cover_image_url.map(str::to_owned),
            waiver_version: seed.waiver_version,
            waiver_text: seed.waiver_text,
            facilities_json: seed.facilities_json,
            requirements_text: seed.requirements_text,
            cancellation_policy: seed.cancellation_policy,
            faq_json: seed.faq_json,
            organizer_announcement: seed.organizer_announcement.map(str::to_owned),
            organizer_announcement_at: seed.organizer_announcement_at,
            route_geojson: seed.route_geojson,
            rpc_address: seed.rpc_address,
            rpc_lat: seed.rpc_lat,
            rpc_lng: seed.rpc_lng,
            rpc_schedule_label: seed.rpc_schedule_label,
            main_session_starts_at: seed.main_session_starts_at,
            qris_recipient_name: seed.qris_recipient_name,
            qris_payload: seed.qris_payload,
            route_published: seed.route_published,
            is_demo_data: seed.is_demo_data,
        })
        .await?;
        return Ok(existing);
    }

    create!(Event {
        tenant_id: seed.tenant_id,
        slug: seed.slug,
        name: seed.name,
        city: seed.city,
        venue: seed.venue,
        meeting_point: seed.meeting_point,
        timezone: seed.timezone,
        status: seed.status,
        is_featured: seed.is_featured,
        summary: seed.summary,
        cover_variant: seed.cover_variant,
        accent_color: seed.accent_color.map(str::to_owned),
        terrain: seed.terrain,
        atmosphere_color: seed.atmosphere_color.map(str::to_owned),
        cover_image_url: seed.cover_image_url.map(str::to_owned),
        waiver_version: seed.waiver_version,
        waiver_text: seed.waiver_text,
        facilities_json: seed.facilities_json,
        requirements_text: seed.requirements_text,
        cancellation_policy: seed.cancellation_policy,
        faq_json: seed.faq_json,
        organizer_announcement: seed.organizer_announcement.map(str::to_owned),
        organizer_announcement_at: seed.organizer_announcement_at,
        registration_opens_at: seed.registration_opens_at,
        registration_closes_at: seed.registration_closes_at,
        rpc_location: seed.rpc_location,
        rpc_schedule_label: seed.rpc_schedule_label,
        rpc_address: seed.rpc_address,
        rpc_lat: seed.rpc_lat,
        rpc_lng: seed.rpc_lng,
        main_session_starts_at: seed.main_session_starts_at,
        closed_at: seed.closed_at,
        gallery_opens_at: seed.gallery_opens_at,
        route_summary: seed.route_summary,
        route_revision_label: seed.route_revision_label,
        route_published: seed.route_published,
        route_geojson: seed.route_geojson,
        qris_recipient_name: seed.qris_recipient_name,
        qris_payload: seed.qris_payload,
        is_demo_data: seed.is_demo_data,
    })
    .await
}

struct CategorySeed<'a> {
    event_id: i64,
    code: &'a str,
    name: &'a str,
    price_idr: i32,
    fee_idr: i32,
    distance_meters: i32,
    cutoff_minutes: i32,
    capacity: i32,
    confirmed_count: i32,
    active_reserved_count: i32,
    flag_off_label: &'a str,
    sort_order: i32,
}

async fn upsert_category(seed: CategorySeed<'_>) -> laravel::Result<EventCategory> {
    if let Some(mut existing) = EventCategory::first_where(
        EventCategory::event_id.eq(seed.event_id) & EventCategory::code.eq(seed.code),
    )
    .await?
    {
        update!(existing {
            distance_meters: seed.distance_meters,
            cutoff_minutes: seed.cutoff_minutes,
            fee_idr: seed.fee_idr,
        })
        .await?;
        return Ok(existing);
    }

    create!(EventCategory {
        event_id: seed.event_id,
        code: seed.code,
        name: seed.name,
        price_idr: seed.price_idr,
        fee_idr: seed.fee_idr,
        distance_meters: seed.distance_meters,
        cutoff_minutes: seed.cutoff_minutes,
        capacity: seed.capacity,
        confirmed_count: seed.confirmed_count,
        active_reserved_count: seed.active_reserved_count,
        flag_off_label: seed.flag_off_label,
        sort_order: seed.sort_order,
    })
    .await
}
