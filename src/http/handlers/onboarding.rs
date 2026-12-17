use crate::http::handlers::home;
use crate::http::handlers::presenters::safe_internal_path;
use crate::http::middleware::handle_inertia_requests::{GUEST_PREFS_SESSION_KEY, GuestUiPrefs};
use crate::models::{Event, User};
use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

pub const SEEN_WELCOME_COOKIE: &str = "melaju_seen_welcome";

#[laravel::input]
#[validate(anyone)]
pub struct CompleteIntroInput {
    #[serde(default)]
    pub next: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct SavePreferencesInput {
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub distances: Vec<String>,
    #[serde(default)]
    pub terrain: Option<String>,
    #[serde(default)]
    pub next: Option<String>,
}

pub async fn entry(
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Response> {
    let seen_cookie = request.cookie(SEEN_WELCOME_COOKIE);
    let current_user = auth.user().await?;

    if current_user.is_some() || seen_cookie.as_deref() == Some("1") {
        let page = home::render_home(current_user.as_ref(), &session, &request).await?;
        return Ok(page.into_response());
    }

    Ok(inertia::render("Welcome", props! {}).into_response())
}

pub async fn welcome() -> Page {
    inertia::render("Welcome", props! {})
}

pub async fn intro() -> Page {
    inertia::render("Intro", props! {})
}

pub async fn complete_intro(Valid(form): Valid<CompleteIntroInput>) -> laravel::Result<Redirect> {
    let target = safe_internal_path(form.next.as_deref(), "/home");
    Ok(Redirect::to(target).with_cookie((SEEN_WELCOME_COOKIE, "1")))
}

pub async fn preferences(auth: Auth<User>, session: Session) -> laravel::Result<Page> {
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

    let user = auth.user().await?;
    let (current_city, current_distances, current_terrain) = if let Some(u) = user {
        (u.city.clone(), u.parsed_distances(), u.terrain_preference.clone())
    } else {
        let gp: GuestUiPrefs = session
            .get(GUEST_PREFS_SESSION_KEY)
            .unwrap_or_else(|| GuestUiPrefs {
                city: None,
                distances: Vec::new(),
                terrain: "both".to_owned(),
                reduce_motion: false,
                reduce_transparency: false,
            });
        (gp.city, gp.distances, gp.terrain)
    };

    Ok(inertia::render(
        "Preferences",
        props! {
            cities => cities,
            currentCity => current_city,
            currentDistances => current_distances,
            currentTerrain => current_terrain,
        },
    ))
}

pub async fn save_preferences(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<SavePreferencesInput>,
) -> laravel::Result<Redirect> {
    let clean_city = form
        .city
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let allowed_distances = ["3K", "5K", "10K", "21,1K", "42,2K"];
    let clean_distances: Vec<String> = form
        .distances
        .into_iter()
        .map(|d| d.trim().to_owned())
        .filter(|d| allowed_distances.contains(&d.as_str()))
        .collect();

    let clean_terrain = match form.terrain.as_deref() {
        Some("road") => "road".to_owned(),
        Some("trail") => "trail".to_owned(),
        _ => "both".to_owned(),
    };

    let distances_json = serde_json::to_string(&clean_distances).unwrap_or_else(|_| "[]".to_owned());

    if let Some(mut user) = auth.user().await? {
        let now = laravel::now().timestamp();
        update!(user {
            city: clean_city.clone(),
            distance_preferences: distances_json,
            terrain_preference: clean_terrain.clone(),
            onboarding_completed_at: Some(now),
        })
        .await?;
    } else {
        let mut gp: GuestUiPrefs = session.get(GUEST_PREFS_SESSION_KEY).unwrap_or_default();
        gp.city = clean_city;
        gp.distances = clean_distances;
        gp.terrain = clean_terrain;
        session.put(GUEST_PREFS_SESSION_KEY, gp);
    }

    let target = safe_internal_path(form.next.as_deref(), "/home");
    Ok(Redirect::to(target)
        .with_cookie((SEEN_WELCOME_COOKIE, "1"))
        .with("status", "Preferensi lari disimpan."))
}
