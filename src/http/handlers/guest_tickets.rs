use crate::actions::tickets::expire_stale_qris_reservations;
use crate::http::handlers::presenters::present_ticket_card;
use crate::models::{Event, EventCategory, Registration, Tenant};
use crate::support::tokens::sha256_hex;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    expire_stale_qris_reservations().await?;

    let token_hash = sha256_hex(token.trim());
    let reg = Registration::first_where(Registration::guest_view_token_hash.eq(token_hash.as_str()))
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let event = Event::find_or_fail(reg.event_id).await?;
    let category = EventCategory::find_or_fail(reg.category_id).await?;
    let organizer_name = Tenant::find(event.tenant_id)
        .await?
        .map(|t| t.name)
        .unwrap_or_else(|| "Penyelenggara melaju.run".to_owned());

    let ticket = present_ticket_card(&reg, &event, &organizer_name, &category, Some(token.trim()));

    Ok(inertia::render(
        "GuestTicket",
        props! {
            ticket => ticket,
            guestToken => token,
        },
    ))
}

pub async fn show_order(token: Params<String>) -> laravel::Result<Page> {
    show(token).await
}
