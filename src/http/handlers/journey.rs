use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use crate::config::demo::DemoConfig;
use crate::models::User;
use laravel::auth::Auth;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use serde_json::json;

#[laravel::query]
pub struct JourneyQuery {
    #[serde(default)]
    pub year: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PosterCutoutUploadInput {
    #[validate(
        required,
        extensions("jpg", "jpeg", "png", "webp"),
        max_kilobytes(5120)
    )]
    pub photo: UploadedFile,
    #[serde(default)]
    pub mode: Option<String>,
}

fn is_valid_result_id(raw: &str) -> bool {
    !raw.is_empty()
        && raw.len() <= 64
        && raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn is_valid_year(raw: &str) -> bool {
    raw.len() == 4 && raw.bytes().all(|b| b.is_ascii_digit())
}

fn is_safe_media_filename(raw: &str) -> bool {
    !raw.is_empty()
        && raw.len() <= 160
        && !raw.starts_with('.')
        && raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

fn resolve_python_executable() -> PathBuf {
    #[cfg(windows)]
    let venv_py = PathBuf::from(".venv-rembg/Scripts/python.exe");
    #[cfg(not(windows))]
    let venv_py = PathBuf::from(".venv-rembg/bin/python");

    if venv_py.is_file() {
        venv_py
    } else {
        PathBuf::from("python")
    }
}

fn run_rembg_cutout(input_path: &Path, output_path: &Path) -> bool {
    let script_path = Path::new("scripts/remove_bg.py");
    if !script_path.is_file() || !input_path.is_file() {
        return false;
    }

    let python = resolve_python_executable();
    let Ok(mut child) = Command::new(python)
        .arg("-u")
        .arg(script_path)
        .arg(input_path)
        .arg(output_path)
        .arg("--model")
        .arg("birefnet-general-lite")
        .spawn()
    else {
        return false;
    };

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let res = child.wait();
        let _ = tx.send(res);
    });

    match rx.recv_timeout(Duration::from_secs(45)) {
        Ok(Ok(status)) => status.success() && output_path.is_file(),
        _ => false,
    }
}

pub async fn appearance(auth: Auth<User>) -> laravel::Result<Page> {
    let demo_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    let user = auth.user().await?;
    if user.is_none() && !demo_enabled {
        return Err(laravel::abort(403));
    }

    Ok(inertia::render(
        "ProfileAppearance",
        props! {
            demoEnabled => demo_enabled,
        },
    ))
}

pub async fn index(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    let demo_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    let user = auth.user().await?;
    if user.is_none() && !demo_enabled {
        return Err(laravel::abort(403));
    }

    let query: JourneyQuery = request
        .query()
        .await
        .unwrap_or(JourneyQuery { year: None });
    let initial_year = query
        .year
        .as_deref()
        .map(str::trim)
        .filter(|y| is_valid_year(y))
        .map(str::to_owned);

    Ok(inertia::render(
        "ProfileJourney",
        props! {
            initialYear => initial_year,
            demoEnabled => demo_enabled,
        },
    ))
}

pub async fn race_recap(
    Params(result_id): Params<String>,
    auth: Auth<User>,
) -> laravel::Result<Page> {
    if !is_valid_result_id(&result_id) {
        return Err(laravel::abort(404));
    }
    let demo_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    let user = auth.user().await?;
    if user.is_none() && !demo_enabled {
        return Err(laravel::abort(403));
    }

    Ok(inertia::render(
        "ProfileRaceRecap",
        props! {
            resultId => result_id,
            demoEnabled => demo_enabled,
        },
    ))
}

pub async fn rewind(Params(year): Params<String>, auth: Auth<User>) -> laravel::Result<Page> {
    if !is_valid_year(&year) {
        return Err(laravel::abort(404));
    }
    let demo_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    let user = auth.user().await?;
    if user.is_none() && !demo_enabled {
        return Err(laravel::abort(403));
    }

    Ok(inertia::render(
        "ProfileRewind",
        props! {
            year => year,
            demoEnabled => demo_enabled,
        },
    ))
}

pub async fn upload_cutout(
    auth: Auth<User>,
    Valid(form): Valid<PosterCutoutUploadInput>,
) -> laravel::Result<Response> {
    let demo_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    let user = auth.user().await?;
    if user.is_none() && !demo_enabled {
        return Err(laravel::abort(403));
    }

    let stored_rel = form.photo.store("posters").await?;
    let Some(orig_name_os) = Path::new(&stored_rel).file_name() else {
        return Err(laravel::abort(422));
    };
    let orig_name = orig_name_os.to_string_lossy().into_owned();
    if !is_safe_media_filename(&orig_name) {
        return Err(laravel::abort(422));
    }

    let private_disk_path = PathBuf::from("storage/app/private").join(&stored_rel);
    let orig_abs = if private_disk_path.is_file() {
        private_disk_path
    } else {
        PathBuf::from(&stored_rel)
    };

    let stem = Path::new(&orig_name)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "poster".to_owned());
    let cutout_name = format!("{stem}_cutout.png");
    let cutout_abs = orig_abs
        .parent()
        .map(|p| p.join(&cutout_name))
        .unwrap_or_else(|| PathBuf::from("storage/app/private/posters").join(&cutout_name));

    let memory_only = form.mode.as_deref() == Some("memory");
    let has_cutout = if memory_only {
        false
    } else {
        run_rembg_cutout(&orig_abs, &cutout_abs)
    };
    let original_url = format!("/profile/poster/media/{orig_name}");
    let cutout_url = has_cutout.then(|| format!("/profile/poster/media/{cutout_name}"));
    let notice = if memory_only {
        "Gambar berhasil ditambahkan ke kenangan lomba."
    } else if has_cutout {
        "Subjek berhasil dipisahkan sekali dan disimpan."
    } else {
        "Foto tersimpan. Mode potret standar aktif karena pemisah latar belakang belum tersedia."
    };

    Ok(Json(json!({
        "id": format!("poster-{stem}"),
        "originalUrl": original_url,
        "cutoutUrl": cutout_url,
        "hasCutout": has_cutout,
        "notice": notice,
    }))
    .into_response())
}

pub async fn poster_media(
    Params(filename): Params<String>,
    auth: Auth<User>,
) -> laravel::Result<FileResponse> {
    if !is_safe_media_filename(&filename) {
        return Err(laravel::abort(404));
    }
    let demo_enabled = laravel::config().section::<DemoConfig>().login_enabled;
    let user = auth.user().await?;
    if user.is_none() && !demo_enabled {
        return Err(laravel::abort(403));
    }

    storage::response(&format!("posters/{filename}"))
}
