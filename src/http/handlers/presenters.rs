use crate::actions::tickets::decrypt_guest_token;
use crate::models::{Event, EventCategory, ParticipantNotification, Registration, Tenant, TicketEmail};
use crate::support::tokens::render_qr_svg;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaqItem {
    pub q: String,
    pub a: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryView {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub price_idr: i32,
    pub fee_idr: i32,
    pub total_idr: i32,
    pub price_label: String,
    pub total_label: String,
    pub distance_meters: i32,
    pub distance_label: String,
    pub cutoff_minutes: i32,
    pub cutoff_label: String,
    pub jersey_sizes: Vec<String>,
    pub capacity: i32,
    pub confirmed_count: i32,
    pub active_reserved_count: i32,
    pub available_quota: i32,
    pub flag_off_label: String,
    pub is_free: bool,
    pub is_sold_out: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventListView {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub organizer_name: String,
    pub organizer_slug: String,
    pub organizer_initials: String,
    pub city: String,
    pub venue: String,
    pub meeting_point: String,
    pub summary: String,
    pub cover_variant: String,
    pub cover_image_url: Option<String>,
    pub atmosphere_color: String,
    pub accent_color: String,
    pub terrain: String,
    pub terrain_label: String,
    pub is_featured: bool,
    pub is_demo_data: bool,
    pub server_status: String,
    pub session_date_label: String,
    pub opens_at_label: String,
    pub closes_at_label: String,
    pub category_summary: String,
    pub lowest_price_idr: i32,
    pub lowest_price_label: String,
    pub total_available: i32,
    pub rpc_location: String,
    pub rpc_schedule_label: String,
    pub saved: bool,
    pub categories: Vec<CategoryView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventDetailView {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub organizer_name: String,
    pub organizer_slug: String,
    pub organizer_initials: String,
    pub organizer_contact_email: String,
    pub organizer_contact_phone: Option<String>,
    pub city: String,
    pub venue: String,
    pub meeting_point: String,
    pub timezone: String,
    pub summary: String,
    pub cover_variant: String,
    pub cover_image_url: Option<String>,
    pub atmosphere_color: String,
    pub accent_color: String,
    pub terrain: String,
    pub terrain_label: String,
    pub is_demo_data: bool,
    pub server_status: String,
    pub session_date_label: String,
    pub opens_at_label: String,
    pub closes_at_label: String,
    pub rpc_location: String,
    pub rpc_schedule_label: String,
    pub rpc_address: String,
    pub rpc_lat: Option<f64>,
    pub rpc_lng: Option<f64>,
    pub route_summary: String,
    pub route_revision_label: String,
    pub route_published: bool,
    pub route_geojson: Option<Value>,
    pub waiver_version: String,
    pub waiver_text: String,
    pub facilities: Vec<String>,
    pub requirements_text: String,
    pub cancellation_policy: String,
    pub faq: Vec<FaqItem>,
    pub organizer_announcement: Option<String>,
    pub organizer_announcement_at_label: Option<String>,
    pub qris_recipient_name: String,
    pub saved: bool,
    pub reminded: bool,
    pub categories: Vec<CategoryView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketCardView {
    pub id: i64,
    pub event_id: i64,
    pub event_slug: String,
    pub event_name: String,
    pub organizer_name: String,
    pub city: String,
    pub venue: String,
    pub atmosphere_color: String,
    pub session_date_label: String,
    pub category_code: String,
    pub category_name: String,
    pub distance_meters: i32,
    pub distance_label: String,
    pub price_label: String,
    pub subtotal_idr: i32,
    pub fee_idr: i32,
    pub discount_idr: i32,
    pub total_idr: i32,
    pub total_label: String,
    pub is_free: bool,
    pub flag_off_label: String,
    pub participant_display_name: String,
    pub bib_display_name: Option<String>,
    pub ticket_email: Option<String>,
    pub bib_number: Option<String>,
    pub jersey_size: Option<String>,
    pub status: String,
    pub payment_status: String,
    pub payment_reference: Option<String>,
    pub payment_rejection_reason: Option<String>,
    pub payment_expires_at_label: Option<String>,
    pub payment_proof_uploaded: bool,
    pub waiver_version: Option<String>,
    pub updated_at_label: String,
    pub qris_recipient_name: String,
    pub qris_payload: String,
    pub rpc_status: String,
    pub rpc_status_label: String,
    pub rpc_picked_up_at_label: Option<String>,
    pub rpc_token: Option<String>,
    pub rpc_qr_svg: Option<String>,
    pub rpc_location: String,
    pub rpc_schedule_label: String,
    pub rpc_address: String,
    pub rpc_lat: Option<f64>,
    pub rpc_lng: Option<f64>,
    pub requirements_text: String,
    pub route_summary: String,
    pub route_revision_label: String,
    pub route_published: bool,
    pub route_geojson: Option<Value>,
    pub finish_status: String,
    pub official_time_label: Option<String>,
    pub result_published: bool,
    pub medal_label: Option<String>,
    pub claim_connected: bool,
    pub guest_ticket_path: Option<String>,
    pub is_demo_data: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgendaCardView {
    pub kind: String,
    pub badge_label: String,
    pub title: String,
    pub subtitle: String,
    pub detail_line: String,
    pub cta_label: String,
    pub cta_href: String,
    pub ticket_id: Option<i64>,
    pub can_quick_qr: bool,
    pub bib_number: Option<String>,
    pub rpc_token: Option<String>,
    pub category_code: String,
    pub participant_name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrganizerChipView {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub initials: String,
    pub city: String,
    pub event_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationItemView {
    pub id: i64,
    pub source_label: String,
    pub title: String,
    pub body: String,
    pub target_url: String,
    pub time_label: String,
    pub is_read: bool,
    pub is_today: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileStatsView {
    pub events_joined: usize,
    pub finishes: usize,
    pub official_distance_label: String,
    pub has_verified_results: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MedalItemView {
    pub ticket_id: i64,
    pub event_name: String,
    pub year_label: String,
    pub category_code: String,
    pub medal_label: String,
    pub official_time_label: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientOrderView {
    pub id: i64,
    pub event_id: i64,
    pub category_code: String,
    pub category_name: String,
    pub price_label: String,
    pub participant_display_name: String,
    pub ticket_email: Option<String>,
    pub bib_number: Option<String>,
    pub status: String,
    pub payment_status: String,
    pub payment_reference: Option<String>,
    pub payment_proof_url: Option<String>,
    pub payment_proof_uploaded_at_label: Option<String>,
    pub payment_rejection_reason: Option<String>,
    pub created_at_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevMailboxListItem {
    pub id: i64,
    pub registration_id: i64,
    pub recipient_email: String,
    pub kind: String,
    pub subject: String,
    pub status: String,
    pub sent_at_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevMailboxDetailView {
    pub id: i64,
    pub registration_id: i64,
    pub recipient_email: String,
    pub kind: String,
    pub subject: String,
    pub status: String,
    pub sent_at_label: String,
    pub body_html: String,
    pub body_text: String,
    pub extracted_guest_path: Option<String>,
    pub extracted_claim_path: Option<String>,
}

pub fn safe_internal_path(candidate: Option<&str>, fallback: &str) -> String {
    match candidate.map(str::trim) {
        Some(path) if path.starts_with('/') && !path.starts_with("//") => path.to_owned(),
        _ => fallback.to_owned(),
    }
}

pub fn make_initials(label: &str) -> String {
    let chars: Vec<char> = label
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect();
    if chars.is_empty() {
        "EO".to_owned()
    } else {
        chars.into_iter().collect::<String>().to_uppercase()
    }
}

pub fn format_idr(amount: i32) -> String {
    if amount <= 0 {
        return "Gratis".to_owned();
    }
    let digits = amount.to_string();
    let mut out = String::with_capacity(digits.len() + 4);
    for (idx, ch) in digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    format!("Rp{formatted}")
}

pub fn format_distance_km(meters: i32) -> String {
    if meters % 1000 == 0 {
        format!("{} km", meters / 1000)
    } else {
        let km = (meters as f64) / 1000.0;
        format!("{km:.1} km").replace('.', ",")
    }
}

pub fn format_duration_hms(seconds: i32) -> String {
    let s = seconds.max(0);
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let rem = s % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{rem:02}")
    } else {
        format!("{m:02}:{rem:02}")
    }
}

pub fn format_wib_timestamp(ts: laravel::time::Timestamp) -> String {
    match ts.in_tz("Asia/Jakarta") {
        Ok(zoned) => {
            let month = match zoned.month() {
                1 => "Jan",
                2 => "Feb",
                3 => "Mar",
                4 => "Apr",
                5 => "Mei",
                6 => "Jun",
                7 => "Jul",
                8 => "Agu",
                9 => "Sep",
                10 => "Okt",
                11 => "Nov",
                _ => "Des",
            };
            format!(
                "{:02} {} {} · {:02}:{:02} WIB",
                zoned.day(),
                month,
                zoned.year(),
                zoned.hour(),
                zoned.minute()
            )
        }
        Err(_) => ts.to_string(),
    }
}

pub fn format_terrain_label(terrain: &str) -> String {
    match terrain {
        "trail" => "Trail".to_owned(),
        _ => "Jalan raya".to_owned(),
    }
}

pub fn present_category(cat: &EventCategory) -> CategoryView {
    let available = cat.remaining_quota();
    let total = cat.price_idr + cat.fee_idr;
    CategoryView {
        id: cat.id,
        code: cat.code.clone(),
        name: cat.name.clone(),
        price_idr: cat.price_idr,
        fee_idr: cat.fee_idr,
        total_idr: total,
        price_label: format_idr(cat.price_idr),
        total_label: format_idr(total),
        distance_meters: cat.distance_meters,
        distance_label: format_distance_km(cat.distance_meters),
        cutoff_minutes: cat.cutoff_minutes,
        cutoff_label: format!("COT {} menit", cat.cutoff_minutes),
        jersey_sizes: cat.parsed_jersey_sizes(),
        capacity: cat.capacity,
        confirmed_count: cat.confirmed_count,
        active_reserved_count: cat.active_reserved_count,
        available_quota: available,
        flag_off_label: cat.flag_off_label.clone(),
        is_free: cat.price_idr <= 0,
        is_sold_out: available <= 0,
    }
}

pub fn compute_event_server_status(
    event: &Event,
    categories: &[CategoryView],
    now: laravel::time::Timestamp,
) -> String {
    let base = event.registration_state(now);
    if base == "open"
        && !categories.is_empty()
        && categories.iter().all(|c| c.available_quota <= 0)
    {
        return "sold_out".to_owned();
    }
    base.to_owned()
}

pub fn present_event_list_item(
    event: &Event,
    tenant: Option<&Tenant>,
    categories: &[EventCategory],
    saved: bool,
    now: laravel::time::Timestamp,
) -> EventListView {
    let cat_views: Vec<CategoryView> = categories.iter().map(present_category).collect();
    let total_available: i32 = cat_views.iter().map(|c| c.available_quota).sum();
    let category_summary = if cat_views.is_empty() {
        "Segera dibuka".to_owned()
    } else {
        cat_views
            .iter()
            .map(|c| c.code.clone())
            .collect::<Vec<_>>()
            .join(" / ")
    };

    let lowest_price_idr = cat_views
        .iter()
        .map(|c| c.price_idr)
        .min()
        .unwrap_or(0);

    let lowest_price_label = cat_views
        .iter()
        .min_by_key(|c| c.price_idr)
        .map(|c| {
            if c.price_idr == 0 && cat_views.len() > 1 {
                "Mulai Gratis".to_owned()
            } else {
                c.price_label.clone()
            }
        })
        .unwrap_or_else(|| "Gratis".to_owned());

    let org_name = tenant
        .map(|t| t.name.clone())
        .unwrap_or_else(|| "Penyelenggara".to_owned());
    let org_slug = tenant.map(|t| t.slug.clone()).unwrap_or_default();

    EventListView {
        id: event.id,
        slug: event.slug.clone(),
        name: event.name.clone(),
        organizer_initials: make_initials(&org_name),
        organizer_name: org_name,
        organizer_slug: org_slug,
        city: event.city.clone(),
        venue: event.venue.clone(),
        meeting_point: event.meeting_point.clone(),
        summary: event.summary.clone(),
        cover_variant: event.cover_variant.clone(),
        cover_image_url: event.cover_image_url.clone(),
        atmosphere_color: event
            .atmosphere_color
            .clone()
            .unwrap_or_else(|| "#FF5365".to_owned()),
        accent_color: event
            .accent_color
            .clone()
            .unwrap_or_else(|| "#FF5365".to_owned()),
        terrain_label: format_terrain_label(&event.terrain),
        terrain: event.terrain.clone(),
        is_featured: event.is_featured,
        is_demo_data: event.is_demo_data,
        server_status: compute_event_server_status(event, &cat_views, now),
        session_date_label: format_wib_timestamp(event.main_session_starts_at),
        opens_at_label: format_wib_timestamp(event.registration_opens_at),
        closes_at_label: format_wib_timestamp(event.registration_closes_at),
        category_summary,
        lowest_price_idr,
        lowest_price_label,
        total_available,
        rpc_location: event.rpc_location.clone(),
        rpc_schedule_label: event.rpc_schedule_label.clone(),
        saved,
        categories: cat_views,
    }
}

pub fn present_event_detail(
    event: &Event,
    tenant: Option<&Tenant>,
    categories: &[EventCategory],
    saved: bool,
    reminded: bool,
    now: laravel::time::Timestamp,
) -> EventDetailView {
    let cat_views: Vec<CategoryView> = categories.iter().map(present_category).collect();
    let route_geojson = if event.route_published {
        event
            .route_geojson
            .as_deref()
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
    } else {
        None
    };

    let facilities = serde_json::from_str::<Vec<String>>(&event.facilities_json).unwrap_or_default();
    let faq = serde_json::from_str::<Vec<FaqItem>>(&event.faq_json).unwrap_or_default();
    let org_name = tenant
        .map(|t| t.name.clone())
        .unwrap_or_else(|| "Penyelenggara melaju.run".to_owned());

    EventDetailView {
        id: event.id,
        slug: event.slug.clone(),
        name: event.name.clone(),
        organizer_initials: make_initials(&org_name),
        organizer_name: org_name,
        organizer_slug: tenant.map(|t| t.slug.clone()).unwrap_or_default(),
        organizer_contact_email: tenant
            .map(|t| t.contact_email.clone())
            .unwrap_or_else(|| "halo@melaju.run".to_owned()),
        organizer_contact_phone: tenant.and_then(|t| t.contact_phone.clone()),
        city: event.city.clone(),
        venue: event.venue.clone(),
        meeting_point: event.meeting_point.clone(),
        timezone: event.timezone.clone(),
        summary: event.summary.clone(),
        cover_variant: event.cover_variant.clone(),
        cover_image_url: event.cover_image_url.clone(),
        atmosphere_color: event
            .atmosphere_color
            .clone()
            .unwrap_or_else(|| "#FF5365".to_owned()),
        accent_color: event
            .accent_color
            .clone()
            .unwrap_or_else(|| "#FF5365".to_owned()),
        terrain_label: format_terrain_label(&event.terrain),
        terrain: event.terrain.clone(),
        is_demo_data: event.is_demo_data,
        server_status: compute_event_server_status(event, &cat_views, now),
        session_date_label: format_wib_timestamp(event.main_session_starts_at),
        opens_at_label: format_wib_timestamp(event.registration_opens_at),
        closes_at_label: format_wib_timestamp(event.registration_closes_at),
        rpc_location: event.rpc_location.clone(),
        rpc_schedule_label: event.rpc_schedule_label.clone(),
        rpc_address: event.rpc_address.clone(),
        rpc_lat: event.rpc_lat,
        rpc_lng: event.rpc_lng,
        route_summary: event.route_summary.clone(),
        route_revision_label: event.route_revision_label.clone(),
        route_published: event.route_published,
        route_geojson,
        waiver_version: event.waiver_version.clone(),
        waiver_text: event.waiver_text.clone(),
        facilities,
        requirements_text: event.requirements_text.clone(),
        cancellation_policy: event.cancellation_policy.clone(),
        faq,
        organizer_announcement: event.organizer_announcement.clone(),
        organizer_announcement_at_label: event.organizer_announcement_at.map(format_wib_timestamp),
        qris_recipient_name: event.qris_recipient_name.clone(),
        saved,
        reminded,
        categories: cat_views,
    }
}

pub fn present_ticket_card(
    reg: &Registration,
    event: &Event,
    organizer_name: &str,
    category: &EventCategory,
    raw_guest_token: Option<&str>,
) -> TicketCardView {
    let rpc_qr_svg = if reg.status == "confirmed" {
        reg.rpc_token.as_deref().map(render_qr_svg)
    } else {
        None
    };

    let rpc_status_label = if reg.rpc_status == "picked_up" {
        "Race pack sudah diambil".to_owned()
    } else if reg.status == "confirmed" {
        "Siap diambil".to_owned()
    } else if reg.payment_status == "proof_in_review" {
        "Memeriksa pembayaran".to_owned()
    } else if reg.payment_status == "pending_payment" {
        "Menunggu pembayaran".to_owned()
    } else {
        "Belum terbit".to_owned()
    };

    let route_geojson = if event.route_published {
        event
            .route_geojson
            .as_deref()
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
    } else {
        None
    };

    let guest_path = raw_guest_token
        .map(|tok| format!("/tickets/guest/{tok}"))
        .or_else(|| decrypt_guest_token(reg).map(|tok| format!("/tickets/guest/{tok}")));

    let total_idr = if reg.total_idr > 0 || category.price_idr == 0 {
        reg.total_idr
    } else {
        category.price_idr + category.fee_idr
    };

    let result_published = reg.result_published_at.is_some();

    TicketCardView {
        id: reg.id,
        event_id: event.id,
        event_slug: event.slug.clone(),
        event_name: event.name.clone(),
        organizer_name: organizer_name.to_owned(),
        city: event.city.clone(),
        venue: event.venue.clone(),
        atmosphere_color: event
            .atmosphere_color
            .clone()
            .unwrap_or_else(|| "#FF5365".to_owned()),
        session_date_label: format_wib_timestamp(event.main_session_starts_at),
        category_code: category.code.clone(),
        category_name: category.name.clone(),
        distance_meters: category.distance_meters,
        distance_label: format_distance_km(category.distance_meters),
        price_label: format_idr(category.price_idr),
        subtotal_idr: reg.subtotal_idr,
        fee_idr: reg.fee_idr,
        discount_idr: reg.discount_idr,
        total_idr,
        total_label: format_idr(total_idr),
        is_free: category.price_idr <= 0,
        flag_off_label: category.flag_off_label.clone(),
        participant_display_name: reg.participant_display_name.clone(),
        bib_display_name: reg.bib_display_name.clone(),
        ticket_email: reg.ticket_email.clone(),
        bib_number: reg.bib_number.clone(),
        jersey_size: reg.jersey_size.clone(),
        status: reg.status.clone(),
        payment_status: reg.payment_status.clone(),
        payment_reference: reg.payment_reference.clone(),
        payment_rejection_reason: reg.payment_rejection_reason.clone(),
        payment_expires_at_label: reg.payment_expires_at.map(format_wib_timestamp),
        payment_proof_uploaded: reg.payment_proof_path.is_some(),
        waiver_version: reg.waiver_version.clone(),
        updated_at_label: format_wib_timestamp(reg.updated_at),
        qris_recipient_name: event.qris_recipient_name.clone(),
        qris_payload: event.qris_payload.clone(),
        rpc_status: reg.rpc_status.clone(),
        rpc_status_label,
        rpc_picked_up_at_label: reg.rpc_picked_up_at.map(format_wib_timestamp),
        rpc_token: reg.rpc_token.clone(),
        rpc_qr_svg,
        rpc_location: event.rpc_location.clone(),
        rpc_schedule_label: event.rpc_schedule_label.clone(),
        rpc_address: event.rpc_address.clone(),
        rpc_lat: event.rpc_lat,
        rpc_lng: event.rpc_lng,
        requirements_text: event.requirements_text.clone(),
        route_summary: event.route_summary.clone(),
        route_revision_label: event.route_revision_label.clone(),
        route_published: event.route_published,
        route_geojson,
        finish_status: reg.finish_status.clone(),
        official_time_label: if result_published {
            reg.official_time_seconds.map(format_duration_hms)
        } else {
            None
        },
        result_published,
        medal_label: if result_published {
            reg.medal_label.clone()
        } else {
            None
        },
        claim_connected: reg.user_id.is_some(),
        guest_ticket_path: guest_path,
        is_demo_data: event.is_demo_data,
    }
}

pub fn present_notification(
    item: &ParticipantNotification,
    now: laravel::time::Timestamp,
) -> NotificationItemView {
    let is_today = match (item.created_at.in_tz("Asia/Jakarta"), now.in_tz("Asia/Jakarta")) {
        (Ok(a), Ok(b)) => a.date() == b.date(),
        _ => false,
    };

    NotificationItemView {
        id: item.id,
        source_label: item.source_label.clone(),
        title: item.title.clone(),
        body: item.body.clone(),
        target_url: safe_internal_path(Some(&item.target_url), "/home"),
        time_label: format_wib_timestamp(item.created_at),
        is_read: item.read_at.is_some(),
        is_today,
    }
}

pub fn present_mailbox_detail(email: &TicketEmail) -> DevMailboxDetailView {
    let extracted_guest_path = extract_path(&email.body_text, "/tickets/guest/");
    let extracted_claim_path = extract_path(&email.body_text, "/tickets/claim?token=");

    DevMailboxDetailView {
        id: email.id,
        registration_id: email.registration_id,
        recipient_email: email.recipient_email.clone(),
        kind: email.kind.clone(),
        subject: email.subject.clone(),
        status: email.status.clone(),
        sent_at_label: format_wib_timestamp(email.sent_at.unwrap_or(email.created_at)),
        body_html: email.body_html.clone(),
        body_text: email.body_text.clone(),
        extracted_guest_path,
        extracted_claim_path,
    }
}

fn extract_path(text: &str, needle: &str) -> Option<String> {
    let idx = text.find(needle)?;
    let tail = &text[idx..];
    let end = tail
        .find(|ch: char| ch.is_whitespace() || ch == '"' || ch == '\'' || ch == '<')
        .unwrap_or(tail.len());
    Some(tail[..end].to_owned())
}
