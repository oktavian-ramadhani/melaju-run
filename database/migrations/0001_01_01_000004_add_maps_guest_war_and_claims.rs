use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("events", |table| {
            table.text("route_geojson").nullable();
            table.text("rpc_address").default("");
            table.double("rpc_lat").nullable();
            table.double("rpc_lng").nullable();
            table
                .string("qris_recipient_name")
                .default("Panitia melaju.run");
            table.text("qris_payload").default("");
        })
        .await?;

    tx.schema()
        .alter("registrations", |table| {
            table.string("ticket_email").nullable();
            table.string("guest_view_token_hash").nullable().unique();
            table.text("guest_view_token_encrypted").nullable();
            table.string("payment_status").default("free");
            table.string("payment_reference").nullable();
            table.string("payment_proof_path").nullable();
            table.timestamp("payment_proof_uploaded_at").nullable();
            table.timestamp("payment_expires_at").nullable();
            table.timestamp("payment_reviewed_at").nullable();
            table.big_integer("payment_reviewed_by").nullable();
            table.text("payment_rejection_reason").nullable();
            table.string("idempotency_key").nullable();
            table.timestamp("consent_accepted_at").nullable();
            table.timestamp("claimed_at").nullable();
            table.timestamp("confirmed_at").nullable();
        })
        .await?;

    tx.query(
        "ALTER TABLE registrations
         ALTER COLUMN user_id DROP NOT NULL,
         ALTER COLUMN bib_number DROP NOT NULL,
         ALTER COLUMN rpc_token DROP NOT NULL,
         ALTER COLUMN rpc_token_expires_at DROP NOT NULL",
    )
    .statement()
    .await?;

    tx.query("ALTER TABLE registrations DROP CONSTRAINT IF EXISTS registrations_event_user_unique")
        .statement()
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX registrations_event_user_unique
         ON registrations (event_id, user_id)
         WHERE user_id IS NOT NULL",
    )
    .statement()
    .await?;

    tx.query(
        "CREATE UNIQUE INDEX registrations_event_idempotency_unique
         ON registrations (event_id, idempotency_key)
         WHERE idempotency_key IS NOT NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .create("ticket_claim_tokens", |table| {
            table.id();
            table
                .foreign_id("registration_id")
                .references("registrations")
                .cascade_on_delete();
            table.string("target_email");
            table.string("token_hash").unique();
            table.timestamp("expires_at");
            table.timestamp("used_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamps();
            table.index("registration_id");
        })
        .await?;

    tx.schema()
        .create("ticket_claim_audits", |table| {
            table.id();
            table
                .foreign_id("registration_id")
                .references("registrations")
                .cascade_on_delete();
            table.big_integer("actor_user_id").nullable();
            table.string("action");
            table.text("detail");
            table.timestamp("created_at");
            table.index("registration_id");
        })
        .await?;

    tx.schema()
        .create("ticket_emails", |table| {
            table.id();
            table
                .foreign_id("registration_id")
                .references("registrations")
                .cascade_on_delete();
            table.string("recipient_email");
            table.string("kind");
            table.string("subject");
            table.text("body_html");
            table.text("body_text");
            table.string("status").default("queued");
            table.integer("attempts").default(0);
            table.text("last_error").nullable();
            table.timestamp("sent_at").nullable();
            table.timestamps();
            table.index("registration_id");
            table.index("recipient_email");
        })
        .await?;

    Ok(())
}
