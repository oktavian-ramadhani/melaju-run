use crate::config::demo::DemoConfig;
use crate::http::handlers::presenters::{
    EventListView, MedalItemView, ProfileStatsView, TicketCardView, format_distance_km,
    format_duration_hms, present_event_list_item, present_ticket_card,
};
use crate::models::{Event, EventCategory, Registration, SavedEvent, Tenant, User};
use laravel::auth::{Auth, Authenticated};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OrganizerEventLink {
    id: i64,
    name: String,
    slug: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateProfileInput {
    #[validate(required, min_length(2), max_length(80))]
    pub display_name: String,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    #[validate(max_length(40))]
    pub running_type: Option<String>,
    #[serde(default)]
    #[validate(max_length(20))]
    pub favorite_distance: Option<String>,
    #[serde(default)]
    #[validate(max_length(140))]
    pub runner_bio: Option<String>,
    #[serde(default)]
    #[validate(extensions("jpg", "jpeg", "png", "webp"), max_kilobytes(2048))]
    pub avatar: Option<UploadedFile>,
}

#[laravel::auth::page(login)]
pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let demo_login_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    let now = laravel::now().timestamp();

    let mut ticket_count = 0_u64;
    let mut organizer_events = Vec::new();
    let mut saved_events = Vec::<EventListView>::new();
    let mut history_tickets = Vec::<TicketCardView>::new();
    let mut medals = Vec::<MedalItemView>::new();
    let mut atmosphere_color = "#FF5365".to_owned();
    let mut finishes = 0_usize;
    let mut verified_distance_meters = 0_i32;

    if let Some(ref current_user) = user {
        let regs = Registration::query()
            .filter(Registration::user_id.eq(current_user.id))
            .order_by(Registration::created_at.desc())
            .get()
            .await?;
        ticket_count = regs.len() as u64;

        for (idx, reg) in regs.iter().enumerate() {
            let Some(ev) = Event::find(reg.event_id).await? else {
                continue;
            };
            let Some(cat) = EventCategory::find(reg.category_id).await? else {
                continue;
            };
            if idx == 0
                && let Some(ref col) = ev.atmosphere_color
            {
                atmosphere_color = col.clone();
            }

            let org_name = Tenant::find(ev.tenant_id)
                .await?
                .map(|t| t.name)
                .unwrap_or_else(|| "Penyelenggara".to_owned());

            if reg.finish_status == "finished" && reg.result_published_at.is_some() {
                finishes += 1;
                verified_distance_meters += cat.distance_meters;
                let year = ev
                    .main_session_starts_at
                    .in_tz("Asia/Jakarta")
                    .map(|z| z.year().to_string())
                    .unwrap_or_else(|_| "2027".to_owned());
                medals.push(MedalItemView {
                    ticket_id: reg.id,
                    event_name: ev.name.clone(),
                    year_label: year,
                    category_code: cat.code.clone(),
                    medal_label: reg
                        .medal_label
                        .clone()
                        .unwrap_or_else(|| format!("Finisher {}", cat.code)),
                    official_time_label: reg.official_time_seconds.map(format_duration_hms),
                });
            }

            if reg.status == "confirmed" {
                history_tickets.push(present_ticket_card(reg, &ev, &org_name, &cat, None));
            }
        }

        let saved_rows = SavedEvent::query()
            .filter(SavedEvent::user_id.eq(current_user.id))
            .order_by(SavedEvent::created_at.desc())
            .get()
            .await?;
        for row in saved_rows {
            let Some(ev) = Event::find(row.event_id).await? else {
                continue;
            };
            if ev.status != "published" {
                continue;
            }
            let tenant = Tenant::find(ev.tenant_id).await?;
            let cats = EventCategory::query()
                .filter(EventCategory::event_id.eq(ev.id))
                .order_by(EventCategory::sort_order.asc())
                .get()
                .await?;
            saved_events.push(present_event_list_item(
                &ev,
                tenant.as_ref(),
                &cats,
                true,
                now,
            ));
        }

        let tenants = Tenant::query()
            .filter(Tenant::owner_user_id.eq(current_user.id))
            .get()
            .await?;

        for tenant in tenants {
            let events = Event::query()
                .filter(Event::tenant_id.eq(tenant.id))
                .order_by(Event::id.asc())
                .get()
                .await?;
            for event in events {
                organizer_events.push(OrganizerEventLink {
                    id: event.id,
                    name: event.name,
                    slug: event.slug,
                });
            }
        }
    }

    let stats = ProfileStatsView {
        events_joined: ticket_count as usize,
        finishes,
        official_distance_label: if finishes > 0 {
            format_distance_km(verified_distance_meters)
        } else {
            "-".to_owned()
        },
        has_verified_results: finishes > 0,
    };

    Ok(inertia::render(
        "Profile",
        props! {
            ticketCount => ticket_count,
            stats => stats,
            medals => medals,
            savedEvents => saved_events,
            historyTickets => history_tickets,
            atmosphereColor => atmosphere_color,
            ownedEvents => organizer_events,
            demoLoginEnabled => demo_login_enabled,
        },
    ))
}

pub async fn show_v1(auth: Auth<User>) -> laravel::Result<Page> {
    show(auth).await
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let published = Event::query()
        .filter(Event::status.eq("published"))
        .order_by(Event::city.asc())
        .get()
        .await?;
    let mut cities = Vec::<String>::new();
    for ev in published {
        if !cities.contains(&ev.city) {
            cities.push(ev.city);
        }
    }
    for preset_city in ["Surakarta", "Bandung", "Yogyakarta", "Semarang", "Jakarta"] {
        if !cities.iter().any(|c| c.eq_ignore_ascii_case(preset_city)) {
            cities.push(preset_city.to_owned());
        }
    }

    let is_standard_demo = user.email.eq_ignore_ascii_case("demo.oktavianramadhani@melaju.run")
        || user.email.eq_ignore_ascii_case("surel.oktavianramadhan@gmail.com");

    let display_name = user.effective_display_name().to_owned();
    let initials = user.initials();
    let current_running_type = user.running_type.clone().unwrap_or_else(|| {
        if user.terrain_preference == "trail" {
            "Trail Runner".to_owned()
        } else {
            "Road Runner".to_owned()
        }
    });
    let current_favorite_distance = user
        .parsed_distances()
        .into_iter()
        .next()
        .unwrap_or_else(|| {
            if user.running_type.is_some() {
                String::new()
            } else {
                "5K".to_owned()
            }
        });
    let current_runner_bio = user.runner_bio.clone().unwrap_or_else(|| {
        if is_standard_demo {
            "Pace boleh 11:11, dokumentasi harus cinematic.".to_owned()
        } else {
            String::new()
        }
    });

    Ok(inertia::render(
        "ProfileEdit",
        props! {
            cities => cities,
            profile => serde_json::json!({
                "displayName": display_name,
                "city": user.city.unwrap_or_default(),
                "phone": user.phone.unwrap_or_default(),
                "runningType": current_running_type,
                "favoriteDistance": current_favorite_distance,
                "runnerBio": current_runner_bio,
                "avatarUrl": user.avatar_url,
                "initials": initials,
            }),
        },
    ))
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfileInput>,
) -> laravel::Result<Redirect> {
    let clean_display = form.display_name.trim().to_owned();
    let clean_city = form
        .city
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let clean_phone = form
        .phone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let next_running_type = match form.running_type.as_deref() {
        Some(raw) => Some(raw.trim().to_owned()),
        None => user.running_type.clone(),
    };
    let next_runner_bio = match form.runner_bio.as_deref() {
        Some(raw) => Some(raw.trim().to_owned()),
        None => user.runner_bio.clone(),
    };
    let next_distance_preferences = match form.favorite_distance.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                "[]".to_owned()
            } else {
                let mut list = vec![trimmed.to_owned()];
                for existing in user.parsed_distances() {
                    if !existing.eq_ignore_ascii_case(trimmed) {
                        list.push(existing);
                    }
                }
                serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_owned())
            }
        }
        None => user.distance_preferences.clone(),
    };

    let mut next_avatar = user.avatar_url.clone();
    if let Some(file) = form.avatar {
        let stored_path = file.store("avatars").await?;
        next_avatar = Some(stored_path);
    }

    update!(user {
        display_name: Some(clean_display),
        city: clean_city,
        phone: clean_phone,
        running_type: next_running_type,
        runner_bio: next_runner_bio,
        distance_preferences: next_distance_preferences,
        avatar_url: next_avatar,
    })
    .await?;

    Ok(Redirect::to("/profil").with("status", "Profil berhasil diperbarui."))
}

pub async fn avatar_file(
    Params(user_id): Params<i64>,
    Authenticated(current_user): Authenticated<User>,
) -> laravel::Result<FileResponse> {
    if current_user.id != user_id {
        return Err(laravel::abort(403));
    }
    let path = current_user
        .avatar_url
        .as_deref()
        .ok_or_else(|| laravel::abort(404))?;
    storage::response(path)
}
