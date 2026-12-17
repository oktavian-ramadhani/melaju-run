use crate::http::handlers::presenters::{TicketCardView, present_ticket_card};
use crate::models::{Event, EventCategory, Registration, RegistrationPolicy, Tenant, User};
use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn index_public(auth: Auth<User>) -> laravel::Result<Page> {
    let Some(user) = auth.user().await? else {
        return Ok(inertia::render(
            "Tickets",
            props! {
                isGuest => true,
                tickets => Vec::<TicketCardView>::new(),
                activeTickets => Vec::<TicketCardView>::new(),
                pendingTickets => Vec::<TicketCardView>::new(),
                historyTickets => Vec::<TicketCardView>::new(),
            },
        ));
    };

    render_user_tickets(&user).await
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    render_user_tickets(&user).await
}

async fn render_user_tickets(user: &User) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let registrations = Registration::query()
        .filter(Registration::user_id.eq(user.id))
        .order_by(Registration::created_at.desc())
        .get()
        .await?;

    let mut all_cards = Vec::with_capacity(registrations.len());
    let mut active_with_ts = Vec::new();
    let mut pending = Vec::new();
    let mut history = Vec::new();

    for reg in &registrations {
        let Some(event) = Event::find(reg.event_id).await? else {
            continue;
        };
        let Some(category) = EventCategory::find(reg.category_id).await? else {
            continue;
        };
        let organizer_name = Tenant::find(event.tenant_id)
            .await?
            .map(|t| t.name)
            .unwrap_or_else(|| "Penyelenggara".to_owned());

        let card = present_ticket_card(reg, &event, &organizer_name, &category, None);
        all_cards.push(card.clone());

        let is_past_event = event.closed_at.is_some_and(|c| c <= now)
            || reg.finish_status == "finished"
            || reg.status == "expired"
            || reg.status == "rejected";

        if is_past_event {
            history.push(card);
        } else if reg.status == "confirmed" {
            active_with_ts.push((event.main_session_starts_at, card));
        } else {
            pending.push(card);
        }
    }

    active_with_ts.sort_by_key(|(starts, _)| *starts);
    let active: Vec<TicketCardView> = active_with_ts.into_iter().map(|(_, c)| c).collect();

    Ok(inertia::render(
        "Tickets",
        props! {
            isGuest => false,
            tickets => all_cards,
            activeTickets => active,
            pendingTickets => pending,
            historyTickets => history,
        },
    ))
}

pub async fn show(
    Params(id): Params<i64>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Page> {
    let reg = Registration::find_or_fail(id).await?;
    user.authorize(RegistrationPolicy::view, &reg).await?;

    let event = Event::find_or_fail(reg.event_id).await?;
    let category = EventCategory::find_or_fail(reg.category_id).await?;
    let organizer_name = Tenant::find(event.tenant_id)
        .await?
        .map(|t| t.name)
        .unwrap_or_else(|| "Penyelenggara".to_owned());

    let ticket = present_ticket_card(&reg, &event, &organizer_name, &category, None);

    Ok(inertia::render(
        "TicketDetail",
        props! {
            ticket => ticket,
        },
    ))
}

pub async fn show_v1(
    id: Params<i64>,
    user: Authenticated<User>,
) -> laravel::Result<Page> {
    show(id, user).await
}
