use crate::actions::backups::{
    self, BackupError, RestoreOptions, read_backup_bytes, restore_backup_bytes,
};
use crate::http::handlers::cms_backups::authorize_cms_operator;
use crate::models::User;
use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::prelude::*;

#[laravel::input]
#[validate(authenticated)]
pub struct RestoreUploadInput {
    #[validate(required, extensions("zip"), max_kilobytes(256_000))]
    pub archive: UploadedFile,
    #[validate(required, max_length(20))]
    pub confirm_text: String,
    #[serde(default)]
    pub restore_database: bool,
    #[serde(default)]
    pub restore_public_images: bool,
    #[serde(default)]
    pub restore_storage_files: bool,
    #[serde(default)]
    pub replace_existing_files: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RestoreSavedInput {
    #[validate(required, max_length(20))]
    pub confirm_text: String,
    #[serde(default)]
    pub restore_database: bool,
    #[serde(default)]
    pub restore_public_images: bool,
    #[serde(default)]
    pub restore_storage_files: bool,
    #[serde(default)]
    pub replace_existing_files: bool,
}

fn finish_restore_redirect(
    result: Result<backups::RestoreSummary, BackupError>,
) -> laravel::Result<Redirect> {
    match result {
        Ok(summary) => Ok(Redirect::to("/cms/backup").with(
            "status",
            format!(
                "Restore berhasil ({} tabel / {} baris, {} berkas dipulihkan, {} berkas lama dibersihkan). Snapshot pengaman otomatis: {}.",
                summary.restored_tables,
                summary.restored_rows,
                summary.restored_files,
                summary.removed_stale_files,
                summary.safety_backup_filename
            ),
        )),
        Err(BackupError::InvalidArchive(reason)) => {
            Ok(Redirect::to("/cms/backup").with("error", reason))
        }
        Err(BackupError::Framework(err)) => Err(err),
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<RestoreUploadInput>,
) -> laravel::Result<Redirect> {
    authorize_cms_operator(&user)?;

    if !form.confirm_text.trim().eq_ignore_ascii_case("RESTORE") {
        return Ok(Redirect::to("/cms/backup").with(
            "error",
            "Ketik kata RESTORE dengan tepat untuk mengonfirmasi pemulihan data.",
        ));
    }

    let bytes = form.archive.bytes().await?;
    let options = RestoreOptions {
        restore_database: form.restore_database,
        restore_public_images: form.restore_public_images,
        restore_storage_files: form.restore_storage_files,
        replace_existing_files: form.replace_existing_files,
    };

    let res = restore_backup_bytes(&bytes, options, &user.email).await;
    finish_restore_redirect(res)
}

pub async fn update(
    Params(filename): Params<String>,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<RestoreSavedInput>,
) -> laravel::Result<Redirect> {
    authorize_cms_operator(&user)?;

    if !form.confirm_text.trim().eq_ignore_ascii_case("RESTORE") {
        return Ok(Redirect::to("/cms/backup").with(
            "error",
            "Ketik kata RESTORE dengan tepat untuk mengonfirmasi pemulihan data.",
        ));
    }

    let bytes = read_backup_bytes(&filename).await?;
    let options = RestoreOptions {
        restore_database: form.restore_database,
        restore_public_images: form.restore_public_images,
        restore_storage_files: form.restore_storage_files,
        replace_existing_files: form.replace_existing_files,
    };

    let res = restore_backup_bytes(&bytes, options, &user.email).await;
    finish_restore_redirect(res)
}
