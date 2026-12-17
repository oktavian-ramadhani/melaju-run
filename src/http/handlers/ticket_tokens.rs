use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;
use laravel::time::ToSpan;

use crate::http::handlers::presenters::present_ticket_card;
use crate::http::handlers::tickets;
use crate::models::{Registration, RegistrationPolicy, Tenant, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(ticket_id): Params<i64>,
    request: Request,
) -> laravel::Result<Response> {
    let mut registration = Registration::query()
        .with((Registration::event, Registration::category))
        .find_or_fail(ticket_id)
        .await?;

    user.authorize(RegistrationPolicy::refresh_token, &registration)
        .await?;

    if registration.status != "confirmed" {
        laravel::abort!(409);
    }

    let next_token = format!("mrpc_v1_{}", str::random(28));
    let next_expiry = laravel::now().timestamp().plus(45.days());

    update!(registration {
        rpc_token: Some(next_token),
        rpc_token_expires_at: Some(next_expiry),
    })
    .await?;

    if request.wants_json() && request.header("x-inertia").is_none() {
        let organizer_name = Tenant::find(registration.event.tenant_id)
            .await?
            .map(|t| t.name)
            .unwrap_or_else(|| "Penyelenggara".to_owned());
        let dto = present_ticket_card(
            &registration,
            &registration.event,
            &organizer_name,
            &registration.category,
            None,
        );
        return Ok(Json(serde_json::json!({ "ticket": dto })).into_response());
    }

    Ok(redirect!(tickets::show, registration.id)
        .with("status", "Token QR berhasil diperbarui.")
        .into_response())
}
