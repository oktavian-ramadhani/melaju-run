use app::seeders;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn runner_profile_journey_recap_and_rewind_routes_render_cleanly(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    // Guest or demo preview routes work cleanly when DEMO_LOGIN_ENABLED=true
    app.get("/profile")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile");

    app.get("/profil")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile");

    app.get("/profile/appearance")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ProfileAppearance");

    app.get("/profile/journey")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ProfileJourney");

    app.get("/profile/journey?year=2026")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ProfileJourney")
        .equals("initialYear", "2026");

    app.get("/profile/journey/races/r3")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ProfileRaceRecap")
        .equals("resultId", "r3");

    app.get("/profile/journey/rewind/2026")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ProfileRewind")
        .equals("year", "2026");

    // Invalid result id or year format returns 404
    app.get("/profile/journey/rewind/abcd").await.assert_not_found();

    // Demo login defaults to Oktavian Ramadhani (demo.oktavianramadhani@melaju.run)
    // and profile starts clean with 0 medals and 0 historyTickets.
    let demo_login_resp = app
        .post("/demo-login")
        .form([("next", "/profil")])
        .await;
    demo_login_resp.assert_redirect_to("/profil");

    app.get("/profil")
        .with_cookies_from(&demo_login_resp)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile")
        .equals("auth.user.email", "demo.oktavianramadhani@melaju.run")
        .has_count("medals", 0)
        .has_count("historyTickets", 0);

    // Cutout endpoint rejects empty upload with validation error & rejects path traversal on media fetch
    app.post("/profile/poster/cutout")
        .header("Accept", "application/json")
        .await
        .assert_status(422);

    app.get("/profile/poster/media/..bad.png")
        .await
        .assert_not_found();

    // Regressions on existing core pages remain intact
    app.get("/home")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home");

    app.get("/tiket")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tickets");

    app.get("/event/testrun2027/daftar")
        .await
        .assert_ok()
        .assert_inertia()
        .component("EventRegister");

    Ok(())
}
