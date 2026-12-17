use crate::http::handlers::{
    client_orders, cms_backup_restores, cms_backups, demo_sessions, dev_brand_motion, dev_mailbox,
    events, guest_payment_proofs, guest_tickets, home, journey, notifications, onboarding, photos,
    profile, registered_users, registrations, saved_events, sessions, settings,
    ticket_claim_resends, ticket_claims, ticket_tokens, tickets,
};
use laravel::auth::Authenticate;
use laravel::http::middleware::{LimitUploads, Timeout};
use laravel::prelude::*;
use laravel::time::ToSpan;

pub fn routes(route: &mut Router) {
    // Entry, Welcome, Intro & Preferences
    route.get("/", onboarding::entry);
    route.get("/welcome", onboarding::welcome);
    route.get("/intro", onboarding::intro);
    route.post("/intro/selesai", onboarding::complete_intro);
    route.get("/preferensi", onboarding::preferences);
    route.post("/preferensi", onboarding::save_preferences);
    route.post("/tampilan", settings::update_guest_display);

    // Home, Discovery & Event Details (Indonesian + legacy aliases)
    route.get("/home", home::index);
    route.get("/jelajah", events::index);
    route.get("/explore", events::index_legacy);
    route.get("/event/{slug}", events::show);
    route.get("/e/{slug}", events::show_legacy);

    // Melaju Photos (Phase 6A, gated by PHOTOS_ENABLED; static subroutes registered before {photo_id})
    route.get("/photos", photos::index);
    route.get("/photos/{event}", photos::show);
    route.get("/photos/{event}/selfie", photos::selfie);
    route.get("/photos/{event}/bib", photos::bib);
    route.get("/photos/{event}/results", photos::results);
    route.get("/photos/{event}/{photo_id}", photos::detail);

    // 4-step Checkout & Guest Ticket War
    route.get("/event/{slug}/daftar", registrations::create);
    route.get("/e/{slug}/register", registrations::create_legacy);
    route.post("/event/{slug}/registrations", registrations::store);
    route.post("/e/{slug}/registrations", registrations::store_legacy);

    // Guest Ticket / Order Status & Payment Proof
    route.get("/pesanan/{token}", guest_tickets::show_order);
    route.get("/tickets/guest/{token}", guest_tickets::show);
    route.post("/tickets/guest/{token}/proof", guest_payment_proofs::store);
    route.post(
        "/tickets/guest/{token}/resend-claim",
        ticket_claim_resends::store_from_guest,
    );

    // Account Claim Flow
    route.get("/tickets/claim", ticket_claims::show);
    route.post(
        "/tickets/claim/switch-account",
        ticket_claims::switch_account,
    );
    route.post(
        "/tickets/claim/resend",
        ticket_claim_resends::store_from_claim_session,
    );

    // Public-entry tabs (show friendly guest prompt rather than hard redirect)
    route.get("/tiket", tickets::index_public);
    route.get("/kabar", notifications::index);
    route.get("/profil", profile::show_v1);
    route.get("/profile", profile::show_v1);
    route.get("/me/profile", profile::show);

    // Runner Profile Appearance, Melaju Journey, Race Recap & Rewind (01 + 02)
    route.get("/profile/appearance", journey::appearance);
    route
        .post("/profile/poster/cutout", journey::upload_cutout)
        .middleware((LimitUploads::megabytes(6), Timeout::after(60.seconds())));
    route.get("/profile/poster/media/{filename}", journey::poster_media);
    route.get("/profile/journey", journey::index);
    route.get("/profile/journey/races/{result_id}", journey::race_recap);
    route.get("/profile/journey/rewind/{year}", journey::rewind);

    // Bookmarks & Reminders (handles guest redirect to /masuk?next=... cleanly)
    route.post("/me/saved/{event_id}", saved_events::toggle_saved);
    route.post("/me/reminders/{event_id}", saved_events::toggle_reminder);

    // Auth Pages & Endpoints
    route.get("/masuk", sessions::create);
    route.get("/daftar", registered_users::create);
    route.get("/pulihkan", sessions::recover_form);
    route.post("/pulihkan", sessions::recover_submit);
    route.post("/register", registered_users::store);
    route.post("/login", sessions::store);
    route.post("/logout", sessions::destroy);
    route.post("/demo-login", demo_sessions::store);

    // Local Dev utilities (DEMO_LOGIN_ENABLED=true only)
    route.get("/dev/brand-motion", dev_brand_motion::show);
    route.get("/dev/mailbox", dev_mailbox::index);
    route.get("/dev/mailbox/{id}", dev_mailbox::show);

    route.middleware(Authenticate).group(|route| {
        route.get("/me/tickets", tickets::index);
        route.get("/me/tickets/{id}", tickets::show);
        route.get("/tiket/{id}", tickets::show_v1);
        route.post("/me/tickets/{id}/refresh-token", ticket_tokens::store);
        route.post("/tickets/claim/confirm", ticket_claims::confirm);

        route.get("/profil/edit", profile::edit);
        route.post("/profil/edit", profile::update_profile);
        route.get("/me/avatar/{user_id}", profile::avatar_file);

        route.get("/pengaturan", settings::show);
        route.post("/pengaturan", settings::update_settings);
        route.post("/pengaturan/sandi", settings::update_password);
        route.get("/pengaturan/hapus-akun", settings::delete_form);
        route.post("/pengaturan/hapus-akun", settings::destroy_account);

        route.post("/kabar/baca", notifications::mark_read);

        route.get("/client/events/{event_id}/orders", client_orders::index);
        route.get(
            "/client/events/{event_id}/orders/{reg_id}/proof",
            client_orders::proof_file,
        );
        route.post(
            "/client/events/{event_id}/orders/{reg_id}/approve",
            client_orders::approve,
        );
        route.post(
            "/client/events/{event_id}/orders/{reg_id}/reject",
            client_orders::reject,
        );

        // CMS Backup & Restore All (Organizer / Superadmin)
        route.get("/cms/backup", cms_backups::index);
        route
            .post("/cms/backups", cms_backups::store)
            .middleware(Timeout::after(3.minutes()));
        route
            .get("/cms/backups/{filename}", cms_backups::show)
            .middleware(Timeout::after(3.minutes()));
        route.delete("/cms/backups/{filename}", cms_backups::destroy);
        route
            .post("/cms/backups/restore", cms_backup_restores::store)
            .middleware(LimitUploads::megabytes(250))
            .middleware(Timeout::after(3.minutes()));
        route
            .post("/cms/backups/{filename}/restore", cms_backup_restores::update)
            .middleware(Timeout::after(3.minutes()));
    });
}
