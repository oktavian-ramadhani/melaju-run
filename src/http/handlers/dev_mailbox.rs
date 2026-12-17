use crate::config::demo::DemoConfig;
use crate::http::handlers::presenters::{
    DevMailboxListItem, format_wib_timestamp, present_mailbox_detail,
};
use crate::models::TicketEmail;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

fn ensure_mailbox_enabled() -> laravel::Result<()> {
    let demo_login_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    if !demo_login_enabled {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn index() -> laravel::Result<Page> {
    ensure_mailbox_enabled()?;

    let rows = TicketEmail::query()
        .order_by(TicketEmail::id.desc())
        .limit(50)
        .get()
        .await?;

    let emails: Vec<DevMailboxListItem> = rows
        .into_iter()
        .map(|row| DevMailboxListItem {
            id: row.id,
            registration_id: row.registration_id,
            recipient_email: row.recipient_email,
            kind: row.kind,
            subject: row.subject,
            status: row.status,
            sent_at_label: format_wib_timestamp(row.sent_at.unwrap_or(row.created_at)),
        })
        .collect();

    Ok(inertia::render(
        "DevMailbox",
        props! {
            emails => emails,
        },
    ))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Page> {
    ensure_mailbox_enabled()?;

    let email = TicketEmail::find_or_fail(id).await?;
    let detail = present_mailbox_detail(&email);

    Ok(inertia::render(
        "DevMailboxShow",
        props! {
            email => detail,
        },
    ))
}
