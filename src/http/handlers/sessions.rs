use crate::config::demo::DemoConfig;
use crate::http::handlers::onboarding::SEEN_WELCOME_COOKIE;
use crate::http::handlers::presenters::safe_internal_path;
use crate::http::handlers::ticket_claims::{self, CLAIM_SESSION_KEY};
use crate::models::{Event, User};
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

#[laravel::query]
pub struct AuthPageQuery {
    #[serde(default)]
    pub next: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
    #[serde(default)]
    pub next: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct RecoverInput {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

pub async fn resolve_auth_context(next: &str) -> laravel::Result<(&'static str, Option<String>)> {
    let trimmed = next.trim();
    let path_only = trimmed.split('?').next().unwrap_or("");
    let slug = if let Some(rest) = path_only.strip_prefix("/event/") {
        rest.split('/').next().unwrap_or("")
    } else if let Some(rest) = path_only.strip_prefix("/e/") {
        rest.split('/').next().unwrap_or("")
    } else {
        ""
    };

    if !slug.is_empty()
        && let Some(ev) = Event::first_where(Event::slug.eq(slug) & Event::status.eq("published")).await?
    {
        return Ok(("event", Some(ev.name)));
    }

    if path_only.starts_with("/tiket")
        || path_only.starts_with("/me/tickets")
        || path_only.starts_with("/tickets/")
    {
        return Ok(("tickets", None));
    }

    Ok(("default", None))
}

pub async fn create(request: Request) -> laravel::Result<Page> {
    let q: AuthPageQuery = request.query().await.unwrap_or(AuthPageQuery { next: None });
    let next = q
        .next
        .as_deref()
        .map(|p| safe_internal_path(Some(p), "/home"))
        .unwrap_or_default();
    let demo_login_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    let (context_kind, context_event_name) = resolve_auth_context(&next).await?;
    let google_login_url: Option<String> = None;

    Ok(inertia::render(
        "AuthLogin",
        props! {
            next => next,
            demoLoginEnabled => demo_login_enabled,
            contextKind => context_kind,
            contextEventName => context_event_name,
            googleLoginUrl => google_login_url,
        },
    ))
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<LoginInput>,
) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;

    if session.has(CLAIM_SESSION_KEY) {
        return Ok(redirect!(ticket_claims::show).with_cookie((SEEN_WELCOME_COOKIE, "1")));
    }

    let target = safe_internal_path(form.next.as_deref(), "/me/profile");
    Ok(Redirect::to(target).with_cookie((SEEN_WELCOME_COOKIE, "1")))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/home").with_cookie((SEEN_WELCOME_COOKIE, "1")))
}

pub async fn recover_form() -> Page {
    inertia::render("AuthRecover", props! {})
}

pub async fn recover_submit(Valid(_form): Valid<RecoverInput>) -> laravel::Result<Redirect> {
    // Neutral response regardless of whether the email exists
    Ok(Redirect::back().with(
        "status",
        "Jika email terdaftar, tautan pemulihan akan dikirim.",
    ))
}
