use crate::http::handlers::onboarding::SEEN_WELCOME_COOKIE;
use crate::http::handlers::presenters::safe_internal_path;
use crate::http::handlers::sessions::resolve_auth_context;
use crate::http::handlers::ticket_claims::{self, CLAIM_SESSION_KEY};
use crate::models::User;
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

#[laravel::query]
pub struct RegisterPageQuery {
    #[serde(default)]
    pub next: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterInput {
    #[validate(required, min_length(2), max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(180), unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8))]
    pub password: Password,
    #[serde(default)]
    pub promo_opt_in: bool,
    #[serde(default)]
    pub next: Option<String>,
}

pub async fn create(request: Request) -> laravel::Result<Page> {
    let q: RegisterPageQuery = request
        .query()
        .await
        .unwrap_or(RegisterPageQuery { next: None });
    let next = q
        .next
        .as_deref()
        .map(|p| safe_internal_path(Some(p), "/preferensi"))
        .unwrap_or_default();

    let (context_kind, context_event_name) = resolve_auth_context(&next).await?;
    let google_login_url: Option<String> = None;

    Ok(inertia::render(
        "AuthRegister",
        props! {
            next => next,
            contextKind => context_kind,
            contextEventName => context_event_name,
            googleLoginUrl => google_login_url,
        },
    ))
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<RegisterInput>,
) -> laravel::Result<Redirect> {
    let clean_name = form.name.trim().to_owned();
    let user = create!(User {
        name: clean_name.as_str(),
        display_name: Some(clean_name.clone()),
        email: form.email.as_str(),
        role: "participant",
        notif_promo: form.promo_opt_in,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    if session.has(CLAIM_SESSION_KEY) {
        return Ok(redirect!(ticket_claims::show).with_cookie((SEEN_WELCOME_COOKIE, "1")));
    }

    let target = if let Some(next_raw) = form.next.as_deref().filter(|s| !s.trim().is_empty()) {
        safe_internal_path(Some(next_raw), "/home")
    } else {
        "/preferensi".to_owned()
    };

    Ok(Redirect::to(target)
        .with_cookie((SEEN_WELCOME_COOKIE, "1"))
        .with("status", "Akun berhasil dibuat."))
}
