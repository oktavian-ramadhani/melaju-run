use crate::config::demo::DemoConfig;
use laravel::inertia::{self, Page, props};

fn ensure_dev_preview_enabled() -> laravel::Result<()> {
    let demo_login_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    if !demo_login_enabled {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn show() -> laravel::Result<Page> {
    ensure_dev_preview_enabled()?;

    Ok(inertia::render("DevBrandMotion", props! {}))
}
