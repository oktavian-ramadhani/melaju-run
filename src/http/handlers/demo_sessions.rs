use laravel::auth::Auth;
use laravel::prelude::*;

use crate::config::demo::DemoConfig;
use crate::http::handlers::presenters::safe_internal_path;
use crate::http::middleware::STANDARD_DEMO_EMAIL;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct DemoParticipantInput {
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub next: Option<String>,
}

pub async fn store(
    auth: Auth<User>,
    Valid(input): Valid<DemoParticipantInput>,
) -> laravel::Result<Redirect> {
    let demo_login_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    if !demo_login_enabled {
        laravel::abort!(404);
    }

    let requested = input
        .email
        .as_deref()
        .map(str::trim)
        .unwrap_or(STANDARD_DEMO_EMAIL);

    let target_email = if requested == "testrun202@gmail.com" || requested == "eo.bandung@demo.melaju.run" {
        "testrun202@gmail.com"
    } else {
        STANDARD_DEMO_EMAIL
    };

    let Some(user) = User::first_where(User::email.eq(target_email)).await? else {
        laravel::abort!(404);
    };

    auth.login(&user).await?;

    let target = safe_internal_path(input.next.as_deref(), "/me/tickets");
    Ok(Redirect::to(target))
}
