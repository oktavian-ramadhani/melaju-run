use crate::actions::backups::{
    self, BackupScope, collect_system_inventory, create_backup, delete_backup, list_saved_backups,
    read_backup_bytes,
};
use crate::models::User;
use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

#[laravel::input]
#[validate(authenticated)]
pub struct CreateBackupInput {
    #[serde(default)]
    pub include_database: bool,
    #[serde(default)]
    pub include_public_images: bool,
    #[serde(default)]
    pub include_storage_files: bool,
    #[serde(default)]
    #[validate(max_length(120))]
    pub note: Option<String>,
}

pub(crate) fn authorize_cms_operator(user: &User) -> laravel::Result<()> {
    if !matches!(user.role.as_str(), "superadmin" | "organizer") {
        return Err(laravel::abort(403));
    }
    Ok(())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    authorize_cms_operator(&user)?;

    let inventory = collect_system_inventory().await?;
    let backups = list_saved_backups().await?;

    Ok(inertia::render(
        "CmsBackup",
        props! {
            inventory => inventory,
            backups => backups,
            maxUploadMb => 250,
            tablesIncluded => backups::BACKUP_TABLES,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CreateBackupInput>,
) -> laravel::Result<Redirect> {
    authorize_cms_operator(&user)?;

    if !form.include_database && !form.include_public_images && !form.include_storage_files {
        return Ok(Redirect::to("/cms/backup").with(
            "error",
            "Pilih minimal satu cakupan data (database, foto publik, atau file storage).",
        ));
    }

    let created = create_backup(
        BackupScope {
            include_database: form.include_database,
            include_public_images: form.include_public_images,
            include_storage_files: form.include_storage_files,
        },
        form.note,
        &user.email,
        "melaju-backup",
    )
    .await?;

    Ok(Redirect::to("/cms/backup").with(
        "status",
        format!(
            "Backup {} selesai ({}, {} baris database, {} berkas media).",
            created.filename, created.size_label, created.table_rows, created.file_count
        ),
    ))
}

pub async fn show(
    Params(filename): Params<String>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Download> {
    authorize_cms_operator(&user)?;

    let bytes = read_backup_bytes(&filename).await?;
    Ok(Download::new(filename, bytes))
}

pub async fn destroy(
    Params(filename): Params<String>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    authorize_cms_operator(&user)?;

    delete_backup(&filename).await?;
    Ok(Redirect::to("/cms/backup").with("status", format!("Arsip {filename} dihapus.")))
}
