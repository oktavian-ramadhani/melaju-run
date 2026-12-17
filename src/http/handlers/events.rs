use crate::actions::tickets::expire_stale_qris_reservations;
use crate::config::photos::PhotosConfig;
use crate::http::handlers::photos::resolve_event_photos_entry;
use crate::http::handlers::presenters::{present_event_detail, present_event_list_item};
use crate::models::{Event, EventCategory, EventReminder, Registration, SavedEvent, Tenant, User};
use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

#[laravel::query]
pub struct ExploreQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub distance: Option<String>,
    #[serde(default)]
    pub terrain: Option<String>,
    #[serde(default)]
    pub price: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub saved: Option<String>,
    #[serde(default)]
    pub organizer: Option<String>,
    #[serde(default)]
    pub sort: Option<String>,
}

pub async fn index(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    expire_stale_qris_reservations().await?;

    let filters: ExploreQuery = request.query().await.unwrap_or(ExploreQuery {
        q: None,
        city: None,
        date: None,
        distance: None,
        terrain: None,
        price: None,
        status: None,
        saved: None,
        organizer: None,
        sort: None,
    });

    let q_raw = filters.q.unwrap_or_default();
    let q = q_raw.trim().to_lowercase();
    let city = filters.city.unwrap_or_default().trim().to_owned();
    let date_filter = filters.date.unwrap_or_else(|| "all".to_owned());
    let distance_filter = filters.distance.unwrap_or_else(|| "all".to_owned());
    let terrain_filter = filters.terrain.unwrap_or_else(|| "all".to_owned());
    let price_filter = filters.price.unwrap_or_else(|| "all".to_owned());
    let status_filter = filters.status.unwrap_or_else(|| "all".to_owned());
    let saved_only = filters.saved.as_deref() == Some("1");
    let organizer_filter = filters.organizer.unwrap_or_default().trim().to_owned();
    let sort_by = filters.sort.unwrap_or_else(|| "date".to_owned());

    let now = laravel::now().timestamp();
    let events = Event::query()
        .filter(Event::status.eq("published"))
        .order_by(Event::is_featured.desc())
        .order_by(Event::main_session_starts_at.asc())
        .get()
        .await?;

    let tenants = Tenant::all().await?;

    let current_user = auth.user().await?;
    let saved_event_ids: Vec<i64> = if let Some(ref user) = current_user {
        SavedEvent::query()
            .filter(SavedEvent::user_id.eq(user.id))
            .get()
            .await?
            .into_iter()
            .map(|s| s.event_id)
            .collect()
    } else {
        Vec::new()
    };

    let user_ticket_event_ids: Vec<i64> = if let Some(ref user) = current_user {
        Registration::query()
            .filter(Registration::user_id.eq(user.id))
            .get()
            .await?
            .into_iter()
            .map(|r| r.event_id)
            .collect()
    } else {
        Vec::new()
    };

    let mut cities = Vec::<String>::new();
    let mut items = Vec::new();

    for event in &events {
        if !cities.contains(&event.city) {
            cities.push(event.city.clone());
        }

        let tenant = tenants.iter().find(|t| t.id == event.tenant_id);
        let is_saved = saved_event_ids.contains(&event.id);

        if saved_only && !is_saved {
            continue;
        }
        if !city.is_empty() && !event.city.eq_ignore_ascii_case(&city) {
            continue;
        }
        if !organizer_filter.is_empty()
            && tenant.is_none_or(|t| t.slug != organizer_filter)
        {
            continue;
        }
        if terrain_filter != "all" && event.terrain != terrain_filter {
            continue;
        }
        if date_filter == "weekend" && event.main_session_starts_at > now.plus(10.days()) {
            continue;
        }
        if date_filter == "month" && event.main_session_starts_at > now.plus(31.days()) {
            continue;
        }

        if !q.is_empty() {
            let org_hay = tenant.map(|t| t.name.to_lowercase()).unwrap_or_default();
            let haystack = format!(
                "{} {} {} {} {}",
                event.name.to_lowercase(),
                event.city.to_lowercase(),
                event.venue.to_lowercase(),
                event.summary.to_lowercase(),
                org_hay
            );
            if !haystack.contains(&q) {
                continue;
            }
        }

        let categories = EventCategory::query()
            .filter(EventCategory::event_id.eq(event.id))
            .order_by(EventCategory::sort_order.asc())
            .get()
            .await?;

        if distance_filter != "all"
            && !categories.iter().any(|c| {
                c.code.eq_ignore_ascii_case(&distance_filter)
                    || (distance_filter == "21K" && c.distance_meters >= 20000)
            })
        {
            continue;
        }

        if price_filter == "free" && !categories.iter().any(|c| c.price_idr <= 0) {
            continue;
        }
        if price_filter == "paid" && !categories.iter().any(|c| c.price_idr > 0) {
            continue;
        }

        let presented = present_event_list_item(event, tenant, &categories, is_saved, now);

        if status_filter == "open" && presented.server_status != "open" {
            continue;
        }
        if status_filter == "sold_out" && presented.server_status != "sold_out" {
            continue;
        }

        items.push((event.main_session_starts_at, presented));
    }

    if sort_by == "price" {
        items.sort_by_key(|(_, item)| item.lowest_price_idr);
    } else if sort_by == "date" {
        items.sort_by_key(|(starts, _)| *starts);
    }

    let final_items: Vec<_> = items.into_iter().map(|(_, item)| item).collect();
    let total_count = final_items.len();

    Ok(inertia::render(
        "Explore",
        props! {
            events => final_items,
            totalCount => total_count,
            cities => cities,
            filters => json!({
                "q": q_raw,
                "city": city,
                "date": date_filter,
                "distance": distance_filter,
                "terrain": terrain_filter,
                "price": price_filter,
                "status": status_filter,
                "saved": if saved_only { "1" } else { "" },
                "organizer": organizer_filter,
                "sort": sort_by,
            }),
            savedEventIds => saved_event_ids,
            userTicketEventIds => user_ticket_event_ids,
        },
    ))
}

pub async fn index_legacy(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    index(auth, request).await
}

pub async fn show(
    Params(slug): Params<String>,
    auth: Auth<User>,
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

    let current_user = auth.user().await?;
    let mut existing_ticket_id: Option<i64> = None;
    let mut saved = false;
    let mut reminded = false;

    if let Some(ref user) = current_user {
        existing_ticket_id = Registration::first_where(
            Registration::event_id.eq(event.id) & Registration::user_id.eq(user.id),
        )
        .await?
        .map(|r| r.id);

        saved = SavedEvent::first_where(
            SavedEvent::user_id.eq(user.id) & SavedEvent::event_id.eq(event.id),
        )
        .await?
        .is_some();

        reminded = EventReminder::first_where(
            EventReminder::user_id.eq(user.id) & EventReminder::event_id.eq(event.id),
        )
        .await?
        .is_some();
    }

    let detail = present_event_detail(
        &event,
        tenant.as_ref(),
        &categories,
        saved,
        reminded,
        laravel::now().timestamp(),
    );

    let app_cfg = laravel::config();
    let photos_cfg = app_cfg.section::<PhotosConfig>();
    let photos_entry = resolve_event_photos_entry(&event.slug, photos_cfg);

    Ok(inertia::render(
        "EventDetail",
        props! {
            event => detail,
            existingTicketId => existing_ticket_id,
            photosEntry => photos_entry,
        },
    ))
}

pub async fn show_legacy(slug: Params<String>, auth: Auth<User>) -> laravel::Result<Page> {
    show(slug, auth).await
}
