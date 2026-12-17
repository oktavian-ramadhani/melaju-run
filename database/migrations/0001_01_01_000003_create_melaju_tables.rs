use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tenants", |table| {
            table.id();
            table.foreign_id("owner_user_id").references("users").cascade_on_delete();
            table.string("name");
            table.string("slug").unique();
            table.string("contact_email");
            table.string("contact_phone").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("events", |table| {
            table.id();
            table.foreign_id("tenant_id").constrained().cascade_on_delete();
            table.string("slug").unique();
            table.string("name");
            table.string("city").index();
            table.string("venue");
            table.string("meeting_point");
            table.string("timezone").default("Asia/Jakarta");
            table.string("status").default("draft").index();
            table.boolean("is_featured").default(false);
            table.text("summary");
            table.string("cover_variant").default("cobalt-stride");
            table.string("accent_color").nullable();
            table.timestamp("registration_opens_at");
            table.timestamp("registration_closes_at");
            table.string("rpc_location");
            table.string("rpc_schedule_label");
            table.timestamp("main_session_starts_at");
            table.timestamp("closed_at").nullable();
            table.timestamp("gallery_opens_at").nullable();
            table.text("route_summary");
            table.string("route_revision_label");
            table.boolean("route_published").default(false);
            table.boolean("is_demo_data").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("event_categories", |table| {
            table.id();
            table.foreign_id("event_id").constrained().cascade_on_delete();
            table.string("code");
            table.string("name");
            table.integer("price_idr").default(0);
            table.integer("capacity");
            table.integer("confirmed_count").default(0);
            table.integer("active_reserved_count").default(0);
            table.string("flag_off_label");
            table.integer("sort_order").default(0);
            table.timestamps();

            table.unique(["event_id", "code"]).name("event_categories_event_code_unique");
        })
        .await?;

    tx.schema()
        .create("registrations", |table| {
            table.id();
            table.foreign_id("event_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").references("event_categories").cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("participant_display_name");
            table.string("bib_number");
            table.string("jersey_size").nullable();
            table.string("status").default("confirmed");
            table.string("rpc_status").default("pending");
            table.timestamp("rpc_picked_up_at").nullable();
            table.string("rpc_token").unique();
            table.timestamp("rpc_token_expires_at");
            table.string("attendance_status").default("none");
            table.timestamp("checked_in_at").nullable();
            table.timestamps();

            table.unique(["event_id", "bib_number"]).name("registrations_event_bib_unique");
            table.unique(["event_id", "user_id"]).name("registrations_event_user_unique");
        })
        .await
}
