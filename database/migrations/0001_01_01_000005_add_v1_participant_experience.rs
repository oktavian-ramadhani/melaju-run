use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("display_name").nullable();
            table.text("avatar_url").nullable();
            table.string("city").nullable();
            table.string("phone").nullable();
            table.text("distance_preferences").default("[]");
            table.string("terrain_preference").default("both");
            table.timestamp("onboarding_completed_at").nullable();
            table.boolean("pref_reduce_motion").default(false);
            table.boolean("pref_reduce_transparency").default(false);
            table.boolean("notif_event_updates").default(true);
            table.boolean("notif_reminders").default(true);
            table.boolean("notif_rpc").default(true);
            table.boolean("notif_results").default(true);
            table.boolean("notif_promo").default(false);
        })
        .await?;

    tx.schema()
        .alter("events", |table| {
            table.string("terrain").default("road");
            table.string("atmosphere_color").nullable();
            table.text("cover_image_url").nullable();
            table.string("waiver_version").default("v1.0-2027");
            table.text("waiver_text").default("");
            table.text("facilities_json").default("[]");
            table.text("requirements_text").default("");
            table.text("cancellation_policy").default("");
            table.text("faq_json").default("[]");
            table.text("organizer_announcement").nullable();
            table.timestamp("organizer_announcement_at").nullable();
        })
        .await?;

    tx.schema()
        .alter("event_categories", |table| {
            table.integer("distance_meters").default(5000);
            table.integer("cutoff_minutes").default(90);
            table.integer("fee_idr").default(0);
            table
                .text("jersey_sizes_json")
                .default(r#"["XS","S","M","L","XL","XXL"]"#);
        })
        .await?;

    tx.schema()
        .alter("registrations", |table| {
            table.string("bib_display_name").nullable();
            table.string("participant_phone").nullable();
            table.string("emergency_contact_name").nullable();
            table.string("emergency_contact_phone").nullable();
            table.integer("subtotal_idr").default(0);
            table.integer("fee_idr").default(0);
            table.integer("discount_idr").default(0);
            table.integer("total_idr").default(0);
            table.string("waiver_version").nullable();
            table.timestamp("waiver_accepted_at").nullable();
            table.string("finish_status").default("pending");
            table.integer("official_time_seconds").nullable();
            table.timestamp("result_published_at").nullable();
            table.string("medal_label").nullable();
        })
        .await?;

    tx.schema()
        .create("saved_events", |table| {
            table.id();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.foreign_id("event_id").references("events").cascade_on_delete();
            table.timestamps();
            table.unique(["user_id", "event_id"]);
        })
        .await?;

    tx.schema()
        .create("event_reminders", |table| {
            table.id();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.foreign_id("event_id").references("events").cascade_on_delete();
            table.timestamps();
            table.unique(["user_id", "event_id"]);
        })
        .await?;

    tx.schema()
        .create("participant_notifications", |table| {
            table.id();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.big_integer("event_id").nullable();
            table.string("source_label");
            table.string("title");
            table.text("body");
            table.string("target_url");
            table.timestamp("read_at").nullable();
            table.timestamp("created_at");
            table.index("user_id");
        })
        .await?;

    Ok(())
}
