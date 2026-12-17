use crate::http::handlers::photos;
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/events/{event_id}/photos/capabilities", photos::api_capabilities);
    route.post("/events/{event_id}/photos/search/face", photos::api_search_face);
    route.post("/events/{event_id}/photos/search/bib", photos::api_search_bib);
    route.get("/events/{event_id}/photos/search/{search_id}", photos::api_search_page);
    route.get("/events/{event_id}/photos/{photo_id}/download", photos::api_download);
    route.post("/events/{event_id}/photos/{photo_id}/report", photos::api_report);
    route.get("/events/{event_id}/photos/{photo_id}", photos::api_detail);

    route.fallback(async || laravel::abort(404));
}
