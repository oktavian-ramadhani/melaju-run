use crate::actions::tickets::expire_stale_qris_reservations;
use crate::http::handlers::onboarding::SEEN_WELCOME_COOKIE;
use crate::http::handlers::presenters::{
    AgendaCardView, OrganizerChipView, format_idr, format_wib_timestamp, make_initials,
    present_event_list_item,
};
use crate::http::middleware::handle_inertia_requests::{GUEST_PREFS_SESSION_KEY, GuestUiPrefs};
use crate::models::{Event, EventCategory, Registration, SavedEvent, Tenant, User};
use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde::Serialize;

#[laravel::query]
pub struct HomeQuery {
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub all_cities: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AnnouncementBanner {
    event_name: String,
    event_slug: String,
    body: String,
    date_label: String,
}

pub async fn index(
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let page = render_home(user.as_ref(), &session, &request).await?;
    Ok(page.with_cookie((SEEN_WELCOME_COOKIE, "1")).into_response())
}

pub async fn render_home(
    user: Option<&User>,
    session: &Session,
    request: &Request,
) -> laravel::Result<Page> {
    expire_stale_qris_reservations().await?;

    let query: HomeQuery = request.query().await.unwrap_or(HomeQuery {
        city: None,
        all_cities: None,
    });

    let pref_city = if let Some(u) = user {
        u.city.clone()
    } else {
        session
            .get::<GuestUiPrefs>(GUEST_PREFS_SESSION_KEY)
            .and_then(|gp| gp.city)
    };

    let explicit_city_query = query
        .city
        .as_deref()
        .map(str::trim)
        .is_some_and(|s| !s.is_empty());

    let mut selected_city = if query.all_cities.as_deref() == Some("1") {
        String::new()
    } else if let Some(c) = query.city.as_deref().map(str::trim) {
        c.to_owned()
    } else {
        pref_city.unwrap_or_default()
    };

    let now = laravel::now().timestamp();
    let weekend_cutoff = now.plus(10.days());

    let all_events = Event::query()
        .filter(Event::status.eq("published"))
        .order_by(Event::main_session_starts_at.asc())
        .get()
        .await?;

    let all_tenants = Tenant::all().await?;

    let saved_event_ids: Vec<i64> = if let Some(u) = user {
        SavedEvent::query()
            .filter(SavedEvent::user_id.eq(u.id))
            .get()
            .await?
            .into_iter()
            .map(|s| s.event_id)
            .collect()
    } else {
        Vec::new()
    };

    let mut cities = Vec::<String>::new();
    for ev in &all_events {
        if !cities.contains(&ev.city) {
            cities.push(ev.city.clone());
        }
    }

    let mut city_events = Vec::new();
    let mut all_presented = Vec::new();
    let mut organizer_map = Vec::<OrganizerChipView>::new();

    for ev in &all_events {
        let tenant = all_tenants.iter().find(|t| t.id == ev.tenant_id);
        let cats = EventCategory::query()
            .filter(EventCategory::event_id.eq(ev.id))
            .order_by(EventCategory::sort_order.asc())
            .get()
            .await?;

        let is_saved = saved_event_ids.contains(&ev.id);
        let item = present_event_list_item(ev, tenant, &cats, is_saved, now);

        if selected_city.is_empty() || ev.city.eq_ignore_ascii_case(&selected_city) {
            city_events.push((ev.main_session_starts_at, item.clone()));
        }
        all_presented.push((ev.main_session_starts_at, item));

        if let Some(t) = tenant {
            if let Some(existing) = organizer_map.iter_mut().find(|o| o.id == t.id) {
                existing.event_count += 1;
            } else {
                organizer_map.push(OrganizerChipView {
                    id: t.id,
                    slug: t.slug.clone(),
                    name: t.name.clone(),
                    initials: make_initials(&t.name),
                    city: ev.city.clone(),
                    event_count: 1,
                });
            }
        }
    }

    let mut empty_for_city = !selected_city.is_empty() && city_events.is_empty();
    let active_list = if empty_for_city && !explicit_city_query {
        selected_city = String::new();
        empty_for_city = false;
        &all_presented
    } else if empty_for_city {
        &Vec::new()
    } else {
        &city_events
    };

    let hero_event = active_list.first().map(|(_, ev)| ev.clone());
    let hero_id = hero_event.as_ref().map(|e| e.id);

    let weekend_events: Vec<_> = all_presented
        .iter()
        .filter(|(starts, ev)| *starts <= weekend_cutoff && Some(ev.id) != hero_id)
        .map(|(_, ev)| ev.clone())
        .collect();

    let upcoming_events: Vec<_> = all_presented
        .iter()
        .filter(|(_, ev)| Some(ev.id) != hero_id)
        .map(|(_, ev)| ev.clone())
        .collect();

    let mut agenda_card: Option<AgendaCardView> = None;
    let mut announcement: Option<AnnouncementBanner> = None;

    if let Some(u) = user {
        let user_regs = Registration::query()
            .filter(Registration::user_id.eq(u.id))
            .order_by(Registration::created_at.desc())
            .get()
            .await?;

        for reg in &user_regs {
            if let Some(ev) = all_events.iter().find(|e| e.id == reg.event_id)
                && let Some(ref body) = ev.organizer_announcement
            {
                announcement = Some(AnnouncementBanner {
                    event_name: ev.name.clone(),
                    event_slug: ev.slug.clone(),
                    body: body.clone(),
                    date_label: ev
                        .organizer_announcement_at
                        .map(format_wib_timestamp)
                        .unwrap_or_else(|| "Kabar terbaru".to_owned()),
                });
                break;
            }
        }

        // Prioritize: 1) Active confirmed RPC/upcoming race, 2) Pending unpaid reservation, 3) Finished
        let mut best_priority = 99_u8;
        for reg in &user_regs {
            let Some(ev) = all_events.iter().find(|e| e.id == reg.event_id) else {
                continue;
            };
            let Some(cat) = EventCategory::find(reg.category_id).await? else {
                continue;
            };

            let (prio, candidate) = if reg.status == "confirmed" && ev.main_session_starts_at <= now.plus(10.days()) {
                (
                    1_u8,
                    AgendaCardView {
                        kind: "rpc_active".to_owned(),
                        badge_label: "Siap pengambilan race pack".to_owned(),
                        title: ev.name.clone(),
                        subtitle: format!(
                            "BIB {} · {}",
                            reg.bib_number.as_deref().unwrap_or("Belum terbit"),
                            cat.name
                        ),
                        detail_line: format!("{} · {}", ev.rpc_location, ev.rpc_schedule_label),
                        cta_label: "Buka tiket".to_owned(),
                        cta_href: format!("/tiket/{}", reg.id),
                        ticket_id: Some(reg.id),
                        can_quick_qr: reg.rpc_token.is_some(),
                        bib_number: reg.bib_number.clone(),
                        rpc_token: reg.rpc_token.clone(),
                        category_code: cat.code.clone(),
                        participant_name: reg.participant_display_name.clone(),
                    },
                )
            } else if reg.payment_status == "pending_payment" || reg.payment_status == "proof_in_review" {
                (
                    2_u8,
                    AgendaCardView {
                        kind: "unpaid".to_owned(),
                        badge_label: if reg.payment_status == "proof_in_review" {
                            "Memeriksa pembayaran".to_owned()
                        } else {
                            "Menunggu pembayaran".to_owned()
                        },
                        title: ev.name.clone(),
                        subtitle: format!("{} · {}", cat.name, format_idr(cat.price_idr + cat.fee_idr)),
                        detail_line: reg
                            .payment_expires_at
                            .map(|ts| format!("Batas waktu {}", format_wib_timestamp(ts)))
                            .unwrap_or_else(|| "Lanjutkan verifikasi pembayaran".to_owned()),
                        cta_label: "Lanjut bayar".to_owned(),
                        cta_href: "/tiket".to_owned(),
                        ticket_id: Some(reg.id),
                        can_quick_qr: false,
                        bib_number: reg.bib_number.clone(),
                        rpc_token: None,
                        category_code: cat.code.clone(),
                        participant_name: reg.participant_display_name.clone(),
                    },
                )
            } else if reg.status == "confirmed" {
                (
                    3_u8,
                    AgendaCardView {
                        kind: "registered".to_owned(),
                        badge_label: "Terdaftar".to_owned(),
                        title: ev.name.clone(),
                        subtitle: format!("{} · {}", format_wib_timestamp(ev.main_session_starts_at), cat.name),
                        detail_line: format!("RPC: {}", ev.rpc_schedule_label),
                        cta_label: "Lihat persiapan".to_owned(),
                        cta_href: format!("/tiket/{}", reg.id),
                        ticket_id: Some(reg.id),
                        can_quick_qr: reg.rpc_token.is_some(),
                        bib_number: reg.bib_number.clone(),
                        rpc_token: reg.rpc_token.clone(),
                        category_code: cat.code.clone(),
                        participant_name: reg.participant_display_name.clone(),
                    },
                )
            } else {
                continue;
            };

            if prio < best_priority {
                best_priority = prio;
                agenda_card = Some(candidate);
            }
        }
    }

    Ok(inertia::render(
        "Home",
        props! {
            selectedCity => selected_city,
            cities => cities,
            emptyForCity => empty_for_city,
            agendaCard => agenda_card,
            announcement => announcement,
            heroEvent => hero_event,
            weekendEvents => weekend_events,
            organizers => organizer_map,
            upcomingEvents => upcoming_events,
            savedEventIds => saved_event_ids,
        },
    ))
}
