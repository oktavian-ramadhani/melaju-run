use crate::config::photos::PhotosConfig;
use crate::models::{Event, Registration, User};
use laravel::auth::Auth;
use laravel::http::{Response, StatusCode};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventPhotosEntry {
    pub enabled: bool,
    pub available: bool,
    pub status_label: String,
    pub href: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoEventDto {
    pub id: String,
    pub slug: String,
    pub real_event_slug: String,
    pub name: String,
    pub date_label: String,
    pub city: String,
    pub cover_image_url: String,
    pub atmosphere_color: String,
    pub published: bool,
    pub indexing_status: String,
    pub bib_format_example: String,
    pub status_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceSearchCapabilitiesDto {
    pub enabled: bool,
    pub mode: String,
    pub max_file_bytes: u64,
    pub allowed_mime: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BibSearchCapabilitiesDto {
    pub enabled: bool,
    pub mode: String,
    pub format_hint: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotosCapabilitiesDto {
    pub event_id: String,
    pub enabled: bool,
    pub face_search: FaceSearchCapabilitiesDto,
    pub bib_search: BibSearchCapabilitiesDto,
    pub allow_browse: bool,
    pub allow_download: bool,
    pub published_photo_count: u32,
    pub indexing_status: String,
    pub retention_days: u32,
    pub model_version: String,
    pub is_simulation: bool,
}

struct DemoPhotoEventDef {
    slug: &'static str,
    real_event_slug: &'static str,
    name: &'static str,
    date_label: &'static str,
    city: &'static str,
    cover_image_url: &'static str,
    atmosphere_color: &'static str,
    published: bool,
    indexing_status: &'static str,
    bib_format_example: &'static str,
    published_photo_count: u32,
    published_photo_ids: &'static [&'static str],
}

const DEMO_PHOTO_EVENTS: &[DemoPhotoEventDef] = &[
    DemoPhotoEventDef {
        slug: "demo-solo-5k",
        real_event_slug: "solo-pagi-fun-run-2027",
        name: "Solo Pagi 5K",
        date_label: "21 Februari 2027",
        city: "Surakarta",
        cover_image_url: "/images/covers/solo-pagi.png",
        atmosphere_color: "#2a446e",
        published: true,
        indexing_status: "ready",
        bib_format_example: "0042",
        published_photo_count: 5,
        published_photo_ids: &["p01", "p02", "p03", "p04", "p05"],
    },
    DemoPhotoEventDef {
        slug: "demo-kota-10k",
        real_event_slug: "testrun2027",
        name: "Kota 10K",
        date_label: "14 Maret 2027",
        city: "Surakarta",
        cover_image_url: "/images/covers/testrun2027.jpg",
        atmosphere_color: "#1b5583",
        published: true,
        indexing_status: "ready",
        bib_format_example: "0042",
        published_photo_count: 1,
        published_photo_ids: &["p07"],
    },
    DemoPhotoEventDef {
        slug: "merbabu-sky-trail-2027",
        real_event_slug: "merbabu-sky-trail-2027",
        name: "Merbabu Sky Trail",
        date_label: "18 April 2027",
        city: "Magelang",
        cover_image_url: "/images/covers/merbabu-trail.png",
        atmosphere_color: "#224d3b",
        published: false,
        indexing_status: "preparing",
        bib_format_example: "0042",
        published_photo_count: 0,
        published_photo_ids: &[],
    },
];

fn find_demo_event(slug: &str) -> Option<&'static DemoPhotoEventDef> {
    DEMO_PHOTO_EVENTS
        .iter()
        .find(|item| item.slug == slug || item.real_event_slug == slug)
}

fn to_event_dto(def: &DemoPhotoEventDef) -> PhotoEventDto {
    PhotoEventDto {
        id: def.slug.to_owned(),
        slug: def.slug.to_owned(),
        real_event_slug: def.real_event_slug.to_owned(),
        name: def.name.to_owned(),
        date_label: def.date_label.to_owned(),
        city: def.city.to_owned(),
        cover_image_url: def.cover_image_url.to_owned(),
        atmosphere_color: def.atmosphere_color.to_owned(),
        published: def.published,
        indexing_status: def.indexing_status.to_owned(),
        bib_format_example: def.bib_format_example.to_owned(),
        status_label: if def.published {
            format!("{} foto terindeks", def.published_photo_count)
        } else {
            "Galeri belum diterbitkan".to_owned()
        },
    }
}

pub fn build_capabilities(event_slug: &str, cfg: &PhotosConfig) -> Option<PhotosCapabilitiesDto> {
    let def = find_demo_event(event_slug)?;
    let in_scope = cfg.is_event_allowed(def.slug) && def.published;
    let face_mode = if in_scope {
        cfg.effective_face_mode()
    } else {
        "off"
    };
    let bib_mode = if in_scope {
        cfg.effective_bib_mode()
    } else {
        "off"
    };

    Some(PhotosCapabilitiesDto {
        event_id: def.slug.to_owned(),
        enabled: cfg.enabled && in_scope,
        face_search: FaceSearchCapabilitiesDto {
            enabled: face_mode != "off",
            mode: face_mode.to_owned(),
            max_file_bytes: cfg.max_query_bytes,
            allowed_mime: vec![
                "image/jpeg".to_owned(),
                "image/png".to_owned(),
                "image/webp".to_owned(),
            ],
        },
        bib_search: BibSearchCapabilitiesDto {
            enabled: bib_mode != "off",
            mode: bib_mode.to_owned(),
            format_hint: "0042 atau A-0042".to_owned(),
        },
        allow_browse: cfg.allow_browse && in_scope,
        allow_download: cfg.allow_download && in_scope,
        published_photo_count: if in_scope {
            def.published_photo_count
        } else {
            0
        },
        indexing_status: def.indexing_status.to_owned(),
        retention_days: cfg.retention_days,
        model_version: cfg.face_model_version.clone(),
        is_simulation: cfg.is_simulation_active() && in_scope,
    })
}

pub fn resolve_event_photos_entry(
    event_slug: &str,
    cfg: &PhotosConfig,
) -> Option<EventPhotosEntry> {
    if !cfg.enabled {
        return None;
    }

    match find_demo_event(event_slug) {
        Some(def) if def.published && cfg.is_event_allowed(def.slug) => Some(EventPhotosEntry {
            enabled: true,
            available: true,
            status_label: "Dokumentasi foto tersedia".to_owned(),
            href: Some(format!("/photos/{}", def.slug)),
        }),
        _ => Some(EventPhotosEntry {
            enabled: true,
            available: false,
            status_label: "Dokumentasi sedang disiapkan panitia".to_owned(),
            href: None,
        }),
    }
}

fn require_allowed_event(
    event_slug: &str,
    cfg: &PhotosConfig,
) -> laravel::Result<&'static DemoPhotoEventDef> {
    if !cfg.enabled {
        return Err(laravel::abort(404));
    }
    let def = find_demo_event(event_slug).ok_or_else(|| laravel::abort(404))?;
    if !def.published || !cfg.is_event_allowed(def.slug) {
        return Err(laravel::abort(404));
    }
    Ok(def)
}

async fn resolve_user_bib_for_event(
    real_event_slug: &str,
    auth: &Auth<User>,
) -> laravel::Result<Option<String>> {
    let Some(user) = auth.user().await? else {
        return Ok(None);
    };
    let Some(event) = Event::first_where(Event::slug.eq(real_event_slug)).await? else {
        return Ok(None);
    };
    let registration = Registration::first_where(
        Registration::event_id.eq(event.id)
            & Registration::user_id.eq(user.id)
            & Registration::status.eq("confirmed"),
    )
    .await?;

    Ok(registration
        .and_then(|reg| reg.bib_number)
        .map(|bib| bib.trim().to_owned())
        .filter(|bib| !bib.is_empty()))
}

fn is_valid_photo_id(raw: &str) -> bool {
    if raw.is_empty() || raw.len() > 64 {
        return false;
    }
    if matches!(raw, "selfie" | "bib" | "results") {
        return false;
    }
    raw.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub async fn index() -> laravel::Result<Page> {
    let app_cfg = laravel::config();
    let cfg = app_cfg.section::<PhotosConfig>();
    if !cfg.enabled {
        return Err(laravel::abort(404));
    }

    let events: Vec<PhotoEventDto> = DEMO_PHOTO_EVENTS
        .iter()
        .filter(|def| !def.published || cfg.is_event_allowed(def.slug))
        .map(to_event_dto)
        .collect();

    Ok(inertia::render(
        "PhotosIndex",
        props! {
            events => events,
            isSimulation => cfg.is_simulation_active(),
            allowBrowse => cfg.allow_browse,
        },
    ))
}

pub async fn show(Params(event_slug): Params<String>) -> laravel::Result<Page> {
    let app_cfg = laravel::config();
    let cfg = app_cfg.section::<PhotosConfig>();
    let def = require_allowed_event(&event_slug, cfg)?;
    let capabilities = build_capabilities(def.slug, cfg).ok_or_else(|| laravel::abort(404))?;

    Ok(inertia::render(
        "PhotosEvent",
        props! {
            photoEvent => to_event_dto(def),
            capabilities => capabilities,
        },
    ))
}

pub async fn selfie(Params(event_slug): Params<String>) -> laravel::Result<Page> {
    let app_cfg = laravel::config();
    let cfg = app_cfg.section::<PhotosConfig>();
    let def = require_allowed_event(&event_slug, cfg)?;
    let capabilities = build_capabilities(def.slug, cfg).ok_or_else(|| laravel::abort(404))?;
    if !capabilities.face_search.enabled {
        return Err(laravel::abort(404));
    }

    Ok(inertia::render(
        "PhotosSelfie",
        props! {
            photoEvent => to_event_dto(def),
            capabilities => capabilities,
        },
    ))
}

pub async fn bib(Params(event_slug): Params<String>, auth: Auth<User>) -> laravel::Result<Page> {
    let app_cfg = laravel::config();
    let cfg = app_cfg.section::<PhotosConfig>();
    let def = require_allowed_event(&event_slug, cfg)?;
    let capabilities = build_capabilities(def.slug, cfg).ok_or_else(|| laravel::abort(404))?;
    if !capabilities.bib_search.enabled {
        return Err(laravel::abort(404));
    }

    let user_bib = resolve_user_bib_for_event(def.real_event_slug, &auth).await?;

    Ok(inertia::render(
        "PhotosBib",
        props! {
            photoEvent => to_event_dto(def),
            capabilities => capabilities,
            userBib => user_bib,
        },
    ))
}

pub async fn results(Params(event_slug): Params<String>) -> laravel::Result<Page> {
    let app_cfg = laravel::config();
    let cfg = app_cfg.section::<PhotosConfig>();
    let def = require_allowed_event(&event_slug, cfg)?;
    let capabilities = build_capabilities(def.slug, cfg).ok_or_else(|| laravel::abort(404))?;

    Ok(inertia::render(
        "PhotosResults",
        props! {
            photoEvent => to_event_dto(def),
            capabilities => capabilities,
        },
    ))
}

pub async fn detail(Params((event_slug, photo_id)): Params<(String, String)>) -> laravel::Result<Page> {
    if !is_valid_photo_id(&photo_id) {
        return Err(laravel::abort(404));
    }

    let app_cfg = laravel::config();
    let cfg = app_cfg.section::<PhotosConfig>();
    let def = require_allowed_event(&event_slug, cfg)?;
    let capabilities = build_capabilities(def.slug, cfg).ok_or_else(|| laravel::abort(404))?;
    let is_sim_missing =
        capabilities.is_simulation && !def.published_photo_ids.contains(&photo_id.as_str());

    let page = inertia::render(
        "PhotosDetail",
        props! {
            photoEvent => to_event_dto(def),
            capabilities => capabilities,
            photoId => photo_id.clone(),
        },
    );

    if is_sim_missing {
        return Ok(page.with_status(StatusCode::NOT_FOUND));
    }

    Ok(page)
}

fn api_error_response(status: StatusCode, code: &str, message: &str) -> Response {
    Json(json!({
        "error": {
            "code": code,
            "message": message,
        }
    }))
    .with_status(status)
    .with_header("cache-control", "private, no-store")
}

pub async fn api_capabilities(Params(event_id): Params<String>) -> Response {
    let app_cfg = laravel::config();
    let cfg = app_cfg.section::<PhotosConfig>();
    if !cfg.enabled {
        return api_error_response(
            StatusCode::FORBIDDEN,
            "PHOTOS_DISABLED",
            "Fitur Melaju Photos belum diaktifkan pada lingkungan ini.",
        );
    }

    let Some(def) = find_demo_event(&event_id) else {
        return api_error_response(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "Event tidak ditemukan.",
        );
    };

    if !def.published {
        return api_error_response(
            StatusCode::CONFLICT,
            "EVENT_UNPUBLISHED",
            "Galeri event ini belum diterbitkan.",
        );
    }

    if !cfg.is_event_allowed(def.slug) {
        return api_error_response(
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "Event ini belum dibuka untuk akses Melaju Photos.",
        );
    }

    match build_capabilities(def.slug, cfg) {
        Some(cap) => Json(cap).with_header("cache-control", "private, no-store"),
        None => api_error_response(StatusCode::NOT_FOUND, "NOT_FOUND", "Event tidak ditemukan."),
    }
}

fn api_unimplemented_or_sim_guard(event_id: &str, method_kind: &str) -> Response {
    let app_cfg = laravel::config();
    let cfg = app_cfg.section::<PhotosConfig>();
    if !cfg.enabled {
        return api_error_response(
            StatusCode::FORBIDDEN,
            "PHOTOS_DISABLED",
            "Fitur Melaju Photos sedang dimatikan.",
        );
    }

    let Some(def) = find_demo_event(event_id) else {
        return api_error_response(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "Event tidak ditemukan.",
        );
    };

    if !def.published {
        return api_error_response(
            StatusCode::CONFLICT,
            "EVENT_UNPUBLISHED",
            "Galeri event ini belum diterbitkan.",
        );
    }

    if !cfg.is_event_allowed(def.slug) {
        return api_error_response(
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "Event ini tidak termasuk dalam cakupan Photos aktif.",
        );
    }

    let active_mode = match method_kind {
        "face" => cfg.effective_face_mode(),
        "bib" => cfg.effective_bib_mode(),
        _ => {
            if cfg.is_simulation_active() {
                "mock"
            } else {
                "live"
            }
        }
    };

    if active_mode == "mock" {
        return api_error_response(
            StatusCode::CONFLICT,
            "SIMULATION_CLIENT_ONLY",
            "Mode simulasi 6A berjalan lokal di peramban tanpa mengunggah gambar atau BIB ke server.",
        );
    }

    api_error_response(
        StatusCode::SERVICE_UNAVAILABLE,
        "SEARCH_UNAVAILABLE",
        "Layanan AI backend (Phase 6B/6C) belum dihubungkan pada lingkungan ini.",
    )
}

pub async fn api_search_face(Params(event_id): Params<String>) -> Response {
    api_unimplemented_or_sim_guard(&event_id, "face")
}

pub async fn api_search_bib(Params(event_id): Params<String>) -> Response {
    api_unimplemented_or_sim_guard(&event_id, "bib")
}

pub async fn api_search_page(Params((event_id, _search_id)): Params<(String, String)>) -> Response {
    api_unimplemented_or_sim_guard(&event_id, "general")
}

pub async fn api_detail(Params((event_id, photo_id)): Params<(String, String)>) -> Response {
    if !is_valid_photo_id(&photo_id) {
        return api_error_response(StatusCode::NOT_FOUND, "NOT_FOUND", "Foto tidak ditemukan.");
    }
    api_unimplemented_or_sim_guard(&event_id, "general")
}

pub async fn api_download(Params((event_id, photo_id)): Params<(String, String)>) -> Response {
    if !is_valid_photo_id(&photo_id) {
        return api_error_response(StatusCode::NOT_FOUND, "NOT_FOUND", "Foto tidak ditemukan.");
    }
    api_unimplemented_or_sim_guard(&event_id, "general")
}

pub async fn api_report(Params((event_id, photo_id)): Params<(String, String)>) -> Response {
    if !is_valid_photo_id(&photo_id) {
        return api_error_response(StatusCode::NOT_FOUND, "NOT_FOUND", "Foto tidak ditemukan.");
    }
    api_unimplemented_or_sim_guard(&event_id, "general")
}
