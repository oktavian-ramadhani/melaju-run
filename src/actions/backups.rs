use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::http::handlers::presenters::format_wib_timestamp;
use crate::support::zip_archive::{ZipArchiveWriter, ZipEntry, parse_zip, sanitize_archive_path};

pub const BACKUP_TABLES: &[&str] = &[
    "users",
    "tenants",
    "events",
    "event_categories",
    "registrations",
    "ticket_claim_tokens",
    "ticket_claim_audits",
    "ticket_emails",
    "saved_events",
    "event_reminders",
    "participant_notifications",
];

const BACKUPS_DIR: &str = "storage/app/private/backups";
const PUBLIC_IMAGES_DIR: &str = "public/images";
const PUBLIC_MANIFEST_PATH: &str = "public/manifest.webmanifest";
const STORAGE_PRIVATE_DIR: &str = "storage/app/private";
const STORAGE_PUBLIC_DIR: &str = "storage/app/public";

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupScope {
    pub include_database: bool,
    pub include_public_images: bool,
    pub include_storage_files: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableManifestEntry {
    pub name: String,
    pub archive_path: String,
    pub row_count: usize,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileManifestEntry {
    pub archive_path: String,
    pub group: String,
    pub relative_path: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub format: String,
    pub version: u32,
    pub created_at_ts: i64,
    pub created_at_label: String,
    pub created_by: String,
    pub note: Option<String>,
    pub scope: BackupScope,
    pub tables: Vec<TableManifestEntry>,
    pub files: Vec<FileManifestEntry>,
    pub total_rows: usize,
    pub total_files: usize,
    pub total_file_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableCountView {
    pub name: String,
    pub row_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInventory {
    pub tables: Vec<TableCountView>,
    pub total_db_rows: i64,
    pub public_images_count: usize,
    pub public_images_bytes: u64,
    pub public_images_size_label: String,
    pub storage_files_count: usize,
    pub storage_files_bytes: u64,
    pub storage_files_size_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedBackupItem {
    pub filename: String,
    pub size_bytes: u64,
    pub size_label: String,
    pub created_at_ts: i64,
    pub created_at_label: String,
    pub created_by: String,
    pub note: Option<String>,
    pub scope: BackupScope,
    pub table_rows: usize,
    pub file_count: usize,
    pub is_safety_snapshot: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct RestoreOptions {
    pub restore_database: bool,
    pub restore_public_images: bool,
    pub restore_storage_files: bool,
    pub replace_existing_files: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreSummary {
    pub safety_backup_filename: String,
    pub restored_tables: usize,
    pub restored_rows: usize,
    pub restored_files: usize,
    pub removed_stale_files: usize,
}

#[derive(Debug)]
pub enum BackupError {
    InvalidArchive(String),
    Framework(laravel::Error),
}

impl From<laravel::Error> for BackupError {
    fn from(err: laravel::Error) -> Self {
        Self::Framework(err)
    }
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    if bytes < 1024 * 1024 {
        return format!("{:.1} KB", bytes as f64 / 1024.0);
    }
    format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
}

pub fn is_safe_backup_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 140
        && name.ends_with(".zip")
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn sha256_bytes_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

fn normalize_relative_path(raw: &str) -> Option<String> {
    if raw.is_empty() || raw.contains('\0') || raw.contains('\\') || raw.contains(':') {
        return None;
    }
    let path = Path::new(raw);
    let mut parts = Vec::new();
    for comp in path.components() {
        match comp {
            Component::Normal(os) => {
                let s = os.to_str()?;
                if s.is_empty() || s == "." || s == ".." {
                    return None;
                }
                parts.push(s.to_owned());
            }
            _ => return None,
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

struct DiscoveredDiskFile {
    group: &'static str,
    relative_path: String,
    archive_path: String,
    disk_path: PathBuf,
    size_bytes: u64,
}

fn scan_directory_files(
    base_dir: &Path,
    group: &'static str,
    archive_prefix: &str,
    skip_top_dirs: &[&str],
) -> std::io::Result<Vec<DiscoveredDiskFile>> {
    let mut out = Vec::new();
    if !base_dir.exists() {
        return Ok(out);
    }

    let mut stack = vec![base_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            let file_type = entry.file_type()?;
            if file_type.is_symlink() {
                continue;
            }
            let rel = match path.strip_prefix(base_dir) {
                Ok(r) => r,
                Err(_) => continue,
            };
            let rel_posix = rel
                .components()
                .filter_map(|c| match c {
                    Component::Normal(s) => s.to_str().map(str::to_owned),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("/");
            if rel_posix.is_empty() {
                continue;
            }

            if file_type.is_dir() {
                if let Some(first_seg) = rel_posix.split('/').next()
                    && skip_top_dirs.contains(&first_seg)
                {
                    continue;
                }
                stack.push(path);
            } else if file_type.is_file() {
                let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if name == ".gitignore" || name == ".DS_Store" || name == "Thumbs.db" {
                    continue;
                }
                let size_bytes = entry.metadata()?.len();
                out.push(DiscoveredDiskFile {
                    group,
                    archive_path: format!("{archive_prefix}/{rel_posix}"),
                    relative_path: rel_posix,
                    disk_path: path,
                    size_bytes,
                });
            }
        }
    }

    out.sort_by(|a, b| a.archive_path.cmp(&b.archive_path));
    Ok(out)
}

fn discover_all_media_files(include_public_images: bool, include_storage_files: bool) -> std::io::Result<Vec<DiscoveredDiskFile>> {
    let mut files = Vec::new();
    if include_public_images {
        files.extend(scan_directory_files(
            Path::new(PUBLIC_IMAGES_DIR),
            "public_images",
            "files/public_images",
            &[],
        )?);
        let manifest_path = Path::new(PUBLIC_MANIFEST_PATH);
        if manifest_path.is_file() {
            let size_bytes = std::fs::metadata(manifest_path)?.len();
            files.push(DiscoveredDiskFile {
                group: "public_config",
                relative_path: "manifest.webmanifest".to_owned(),
                archive_path: "files/public_config/manifest.webmanifest".to_owned(),
                disk_path: manifest_path.to_path_buf(),
                size_bytes,
            });
        }
    }
    if include_storage_files {
        files.extend(scan_directory_files(
            Path::new(STORAGE_PRIVATE_DIR),
            "storage_private",
            "files/storage_private",
            &["backups"],
        )?);
        files.extend(scan_directory_files(
            Path::new(STORAGE_PUBLIC_DIR),
            "storage_public",
            "files/storage_public",
            &[],
        )?);
    }
    Ok(files)
}

async fn count_table_rows(table: &str) -> laravel::Result<i64> {
    let count = match table {
        "users" => db::query!("SELECT COUNT(*) FROM users").scalar::<i64>().await?,
        "tenants" => db::query!("SELECT COUNT(*) FROM tenants").scalar::<i64>().await?,
        "events" => db::query!("SELECT COUNT(*) FROM events").scalar::<i64>().await?,
        "event_categories" => {
            db::query!("SELECT COUNT(*) FROM event_categories")
                .scalar::<i64>()
                .await?
        }
        "registrations" => {
            db::query!("SELECT COUNT(*) FROM registrations")
                .scalar::<i64>()
                .await?
        }
        "ticket_claim_tokens" => {
            db::query!("SELECT COUNT(*) FROM ticket_claim_tokens")
                .scalar::<i64>()
                .await?
        }
        "ticket_claim_audits" => {
            db::query!("SELECT COUNT(*) FROM ticket_claim_audits")
                .scalar::<i64>()
                .await?
        }
        "ticket_emails" => {
            db::query!("SELECT COUNT(*) FROM ticket_emails")
                .scalar::<i64>()
                .await?
        }
        "saved_events" => {
            db::query!("SELECT COUNT(*) FROM saved_events")
                .scalar::<i64>()
                .await?
        }
        "event_reminders" => {
            db::query!("SELECT COUNT(*) FROM event_reminders")
                .scalar::<i64>()
                .await?
        }
        "participant_notifications" => {
            db::query!("SELECT COUNT(*) FROM participant_notifications")
                .scalar::<i64>()
                .await?
        }
        _ => None,
    };
    Ok(count.unwrap_or(0))
}

async fn export_table_json(table: &str) -> laravel::Result<String> {
    let json = match table {
        "users" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM users ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "tenants" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM tenants ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "events" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM events ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "event_categories" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM event_categories ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "registrations" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM registrations ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "ticket_claim_tokens" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM ticket_claim_tokens ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "ticket_claim_audits" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM ticket_claim_audits ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "ticket_emails" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM ticket_emails ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "saved_events" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM saved_events ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "event_reminders" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM event_reminders ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        "participant_notifications" => {
            db::query!(
                "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json)::text FROM (SELECT * FROM participant_notifications ORDER BY id ASC) t"
            )
            .scalar::<String>()
            .await?
        }
        _ => Some("[]".to_owned()),
    };

    Ok(json.unwrap_or_else(|| "[]".to_owned()))
}

async fn insert_table_json_tx(
    tx: &mut AnyTransaction<'_>,
    table: &str,
    rows_json: &str,
) -> laravel::Result<()> {
    match table {
        "users" => {
            db::query!(
                tx,
                "INSERT INTO users SELECT * FROM json_populate_recordset(NULL::users, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "tenants" => {
            db::query!(
                tx,
                "INSERT INTO tenants SELECT * FROM json_populate_recordset(NULL::tenants, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "events" => {
            db::query!(
                tx,
                "INSERT INTO events SELECT * FROM json_populate_recordset(NULL::events, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "event_categories" => {
            db::query!(
                tx,
                "INSERT INTO event_categories SELECT * FROM json_populate_recordset(NULL::event_categories, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "registrations" => {
            db::query!(
                tx,
                "INSERT INTO registrations SELECT * FROM json_populate_recordset(NULL::registrations, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "ticket_claim_tokens" => {
            db::query!(
                tx,
                "INSERT INTO ticket_claim_tokens SELECT * FROM json_populate_recordset(NULL::ticket_claim_tokens, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "ticket_claim_audits" => {
            db::query!(
                tx,
                "INSERT INTO ticket_claim_audits SELECT * FROM json_populate_recordset(NULL::ticket_claim_audits, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "ticket_emails" => {
            db::query!(
                tx,
                "INSERT INTO ticket_emails SELECT * FROM json_populate_recordset(NULL::ticket_emails, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "saved_events" => {
            db::query!(
                tx,
                "INSERT INTO saved_events SELECT * FROM json_populate_recordset(NULL::saved_events, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "event_reminders" => {
            db::query!(
                tx,
                "INSERT INTO event_reminders SELECT * FROM json_populate_recordset(NULL::event_reminders, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        "participant_notifications" => {
            db::query!(
                tx,
                "INSERT INTO participant_notifications SELECT * FROM json_populate_recordset(NULL::participant_notifications, CAST({rows_json} AS json))"
            )
            .insert()
            .await?;
        }
        _ => {}
    }
    Ok(())
}

async fn sync_table_sequence_tx(tx: &mut AnyTransaction<'_>, table: &str) -> laravel::Result<()> {
    match table {
        "users" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('users', 'id'), COALESCE((SELECT MAX(id) FROM users), 1), (SELECT COUNT(*) > 0 FROM users))").statement().await?;
        }
        "tenants" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('tenants', 'id'), COALESCE((SELECT MAX(id) FROM tenants), 1), (SELECT COUNT(*) > 0 FROM tenants))").statement().await?;
        }
        "events" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('events', 'id'), COALESCE((SELECT MAX(id) FROM events), 1), (SELECT COUNT(*) > 0 FROM events))").statement().await?;
        }
        "event_categories" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('event_categories', 'id'), COALESCE((SELECT MAX(id) FROM event_categories), 1), (SELECT COUNT(*) > 0 FROM event_categories))").statement().await?;
        }
        "registrations" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('registrations', 'id'), COALESCE((SELECT MAX(id) FROM registrations), 1), (SELECT COUNT(*) > 0 FROM registrations))").statement().await?;
        }
        "ticket_claim_tokens" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('ticket_claim_tokens', 'id'), COALESCE((SELECT MAX(id) FROM ticket_claim_tokens), 1), (SELECT COUNT(*) > 0 FROM ticket_claim_tokens))").statement().await?;
        }
        "ticket_claim_audits" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('ticket_claim_audits', 'id'), COALESCE((SELECT MAX(id) FROM ticket_claim_audits), 1), (SELECT COUNT(*) > 0 FROM ticket_claim_audits))").statement().await?;
        }
        "ticket_emails" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('ticket_emails', 'id'), COALESCE((SELECT MAX(id) FROM ticket_emails), 1), (SELECT COUNT(*) > 0 FROM ticket_emails))").statement().await?;
        }
        "saved_events" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('saved_events', 'id'), COALESCE((SELECT MAX(id) FROM saved_events), 1), (SELECT COUNT(*) > 0 FROM saved_events))").statement().await?;
        }
        "event_reminders" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('event_reminders', 'id'), COALESCE((SELECT MAX(id) FROM event_reminders), 1), (SELECT COUNT(*) > 0 FROM event_reminders))").statement().await?;
        }
        "participant_notifications" => {
            db::query!(tx, "SELECT setval(pg_get_serial_sequence('participant_notifications', 'id'), COALESCE((SELECT MAX(id) FROM participant_notifications), 1), (SELECT COUNT(*) > 0 FROM participant_notifications))").statement().await?;
        }
        _ => {}
    }
    Ok(())
}

pub async fn collect_system_inventory() -> laravel::Result<SystemInventory> {
    let mut tables = Vec::with_capacity(BACKUP_TABLES.len());
    let mut total_db_rows = 0_i64;
    for &table in BACKUP_TABLES {
        let row_count = count_table_rows(table).await?;
        total_db_rows += row_count;
        tables.push(TableCountView {
            name: table.to_owned(),
            row_count,
        });
    }

    let media_summary = tokio::task::spawn_blocking(|| -> std::io::Result<(usize, u64, usize, u64)> {
        let public_files = discover_all_media_files(true, false)?;
        let storage_files = discover_all_media_files(false, true)?;
        let public_bytes = public_files.iter().map(|f| f.size_bytes).sum();
        let storage_bytes = storage_files.iter().map(|f| f.size_bytes).sum();
        Ok((
            public_files.len(),
            public_bytes,
            storage_files.len(),
            storage_bytes,
        ))
    })
    .await
    .map_err(|err| laravel::Error::msg(format!("Gagal memindai berkas sistem: {err}")))?
    .map_err(|err| laravel::Error::msg(format!("Gagal membaca folder media: {err}")))?;

    Ok(SystemInventory {
        tables,
        total_db_rows,
        public_images_count: media_summary.0,
        public_images_bytes: media_summary.1,
        public_images_size_label: format_bytes(media_summary.1),
        storage_files_count: media_summary.2,
        storage_files_bytes: media_summary.3,
        storage_files_size_label: format_bytes(media_summary.3),
    })
}

pub async fn list_saved_backups() -> laravel::Result<Vec<SavedBackupItem>> {
    tokio::task::spawn_blocking(|| -> std::io::Result<Vec<SavedBackupItem>> {
        let dir = Path::new(BACKUPS_DIR);
        if !dir.exists() {
            return Ok(Vec::new());
        }

        let mut items = Vec::new();
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_file() {
                continue;
            }
            let Some(filename) = path.file_name().and_then(|s| s.to_str()).map(str::to_owned) else {
                continue;
            };
            if !is_safe_backup_filename(&filename) {
                continue;
            }
            let size_bytes = entry.metadata()?.len();
            let raw = match std::fs::read(&path) {
                Ok(b) => b,
                Err(_) => continue,
            };
            let parsed_manifest = parse_zip(&raw)
                .ok()
                .and_then(|entries| entries.into_iter().find(|e| e.path == "manifest.json"))
                .and_then(|manifest_entry| serde_json::from_slice::<BackupManifest>(&manifest_entry.data).ok());

            let is_safety_snapshot = filename.starts_with("pre-restore-");
            if let Some(m) = parsed_manifest {
                items.push(SavedBackupItem {
                    filename,
                    size_bytes,
                    size_label: format_bytes(size_bytes),
                    created_at_ts: m.created_at_ts,
                    created_at_label: m.created_at_label,
                    created_by: m.created_by,
                    note: m.note,
                    scope: m.scope,
                    table_rows: m.total_rows,
                    file_count: m.total_files,
                    is_safety_snapshot,
                });
            } else {
                items.push(SavedBackupItem {
                    filename,
                    size_bytes,
                    size_label: format_bytes(size_bytes),
                    created_at_ts: 0,
                    created_at_label: "-".to_owned(),
                    created_by: "-".to_owned(),
                    note: Some("Manifest tidak terbaca".to_owned()),
                    scope: BackupScope {
                        include_database: false,
                        include_public_images: false,
                        include_storage_files: false,
                    },
                    table_rows: 0,
                    file_count: 0,
                    is_safety_snapshot,
                });
            }
        }

        items.sort_by(|a, b| {
            b.created_at_ts
                .cmp(&a.created_at_ts)
                .then_with(|| b.filename.cmp(&a.filename))
        });
        Ok(items)
    })
    .await
    .map_err(|err| laravel::Error::msg(format!("Gagal membaca daftar backup: {err}")))?
    .map_err(|err| laravel::Error::msg(format!("Gagal membaca folder backup: {err}")))
}

pub async fn create_backup(
    scope: BackupScope,
    note: Option<String>,
    actor_email: &str,
    filename_prefix: &str,
) -> laravel::Result<SavedBackupItem> {
    if !scope.include_database && !scope.include_public_images && !scope.include_storage_files {
        return Err(laravel::Error::msg(
            "Pilih minimal satu cakupan data untuk di-backup.",
        ));
    }

    let now_ts = laravel::now().timestamp();
    let created_at_ts = now_ts.as_second();
    let created_at_label = format_wib_timestamp(now_ts);
    let stamp = now_ts
        .in_tz("Asia/Jakarta")
        .map(|z| {
            format!(
                "{:04}{:02}{:02}-{:02}{:02}{:02}",
                z.year(),
                z.month(),
                z.day(),
                z.hour(),
                z.minute(),
                z.second()
            )
        })
        .unwrap_or_else(|_| created_at_ts.to_string());
    let random_suffix = laravel::str::random(4).to_lowercase();
    let safe_prefix = filename_prefix
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-')
        .collect::<String>();
    let filename = format!("{safe_prefix}-{stamp}-{random_suffix}.zip");

    let mut exported_tables = Vec::new();
    let mut table_manifest = Vec::new();
    let mut total_rows = 0_usize;

    if scope.include_database {
        for &table in BACKUP_TABLES {
            let json_text = export_table_json(table).await?;
            let rows: Vec<serde_json::Value> = serde_json::from_str(&json_text)
                .map_err(|err| laravel::Error::msg(format!("Ekspor JSON tabel {table} gagal: {err}")))?;
            let row_count = rows.len();
            total_rows += row_count;
            let archive_path = format!("database/tables/{table}.json");
            let bytes = json_text.into_bytes();
            let sha256 = sha256_bytes_hex(&bytes);
            table_manifest.push(TableManifestEntry {
                name: table.to_owned(),
                archive_path: archive_path.clone(),
                row_count,
                sha256,
            });
            exported_tables.push((archive_path, bytes));
        }
    }

    let clean_note = note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let actor = actor_email.trim().to_owned();
    let filename_clone = filename.clone();
    let created_label_clone = created_at_label.clone();

    let (size_bytes, file_count) = tokio::task::spawn_blocking(move || -> laravel::Result<(u64, usize)> {
        let backups_dir = Path::new(BACKUPS_DIR);
        std::fs::create_dir_all(backups_dir)
            .map_err(|err| laravel::Error::msg(format!("Gagal membuat direktori backup: {err}")))?;

        let disk_files = discover_all_media_files(scope.include_public_images, scope.include_storage_files)
            .map_err(|err| laravel::Error::msg(format!("Gagal memindai media backup: {err}")))?;

        let mut writer = ZipArchiveWriter::new();
        for (path, bytes) in exported_tables {
            writer
                .add_file(&path, &bytes)
                .map_err(|err| laravel::Error::msg(format!("Gagal menulis ZIP tabel: {err}")))?;
        }

        let mut file_manifest = Vec::with_capacity(disk_files.len());
        let mut total_file_bytes = 0_u64;
        for f in disk_files {
            let bytes = std::fs::read(&f.disk_path).map_err(|err| {
                laravel::Error::msg(format!("Gagal membaca file {}: {err}", f.relative_path))
            })?;
            let size_bytes = bytes.len() as u64;
            total_file_bytes += size_bytes;
            let sha256 = sha256_bytes_hex(&bytes);
            writer
                .add_file(&f.archive_path, &bytes)
                .map_err(|err| laravel::Error::msg(format!("Gagal menulis ZIP berkas {}: {err}", f.relative_path)))?;
            file_manifest.push(FileManifestEntry {
                archive_path: f.archive_path,
                group: f.group.to_owned(),
                relative_path: f.relative_path,
                size_bytes,
                sha256,
            });
        }

        let file_count = file_manifest.len();
        let manifest = BackupManifest {
            format: "melaju-full-backup".to_owned(),
            version: 1,
            created_at_ts,
            created_at_label: created_label_clone,
            created_by: actor,
            note: clean_note,
            scope,
            tables: table_manifest,
            files: file_manifest,
            total_rows,
            total_files: file_count,
            total_file_bytes,
        };
        let manifest_bytes = serde_json::to_vec_pretty(&manifest)
            .map_err(|err| laravel::Error::msg(format!("Gagal serialisasi manifest: {err}")))?;
        writer
            .add_file("manifest.json", &manifest_bytes)
            .map_err(|err| laravel::Error::msg(format!("Gagal menulis manifest.json ke ZIP: {err}")))?;

        let zip_bytes = writer.finish();
        let size_bytes = zip_bytes.len() as u64;

        let final_path = backups_dir.join(&filename_clone);
        let temp_path = backups_dir.join(format!("{filename_clone}.tmp"));
        std::fs::write(&temp_path, &zip_bytes)
            .map_err(|err| laravel::Error::msg(format!("Gagal menulis arsip backup: {err}")))?;
        std::fs::rename(&temp_path, &final_path)
            .map_err(|err| laravel::Error::msg(format!("Gagal memfinalisasi arsip backup: {err}")))?;

        Ok((size_bytes, file_count))
    })
    .await
    .map_err(|err| laravel::Error::msg(format!("Tugas pembuatan backup gagal: {err}")))??;

    Ok(SavedBackupItem {
        filename: filename.clone(),
        size_bytes,
        size_label: format_bytes(size_bytes),
        created_at_ts,
        created_at_label,
        created_by: actor_email.trim().to_owned(),
        note: note
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        scope,
        table_rows: total_rows,
        file_count,
        is_safety_snapshot: filename.starts_with("pre-restore-"),
    })
}

pub async fn read_backup_bytes(filename: &str) -> laravel::Result<Vec<u8>> {
    if !is_safe_backup_filename(filename) {
        return Err(laravel::abort(404));
    }
    let path = Path::new(BACKUPS_DIR).join(filename);
    let owned_path = path.clone();
    let bytes = tokio::task::spawn_blocking(move || std::fs::read(&owned_path))
        .await
        .map_err(|err| laravel::Error::msg(format!("Gagal membaca file backup: {err}")))?;
    match bytes {
        Ok(b) => Ok(b),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Err(laravel::abort(404)),
        Err(err) => Err(laravel::Error::msg(format!("Gagal membuka arsip backup: {err}"))),
    }
}

pub async fn delete_backup(filename: &str) -> laravel::Result<()> {
    if !is_safe_backup_filename(filename) {
        return Err(laravel::abort(404));
    }
    let path = Path::new(BACKUPS_DIR).join(filename);
    let res = tokio::task::spawn_blocking(move || std::fs::remove_file(&path))
        .await
        .map_err(|err| laravel::Error::msg(format!("Gagal menghapus file backup: {err}")))?;
    match res {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Err(laravel::abort(404)),
        Err(err) => Err(laravel::Error::msg(format!("Gagal menghapus arsip backup: {err}"))),
    }
}

fn validate_and_unpack_archive(
    zip_bytes: &[u8],
    options: RestoreOptions,
) -> Result<(BackupManifest, HashMap<String, Vec<u8>>), BackupError> {
    if !options.restore_database && !options.restore_public_images && !options.restore_storage_files {
        return Err(BackupError::InvalidArchive(
            "Pilih minimal satu cakupan data yang ingin dipulihkan.".to_owned(),
        ));
    }

    let entries = parse_zip(zip_bytes).map_err(|err| BackupError::InvalidArchive(err.to_string()))?;
    let mut entry_map: HashMap<String, Vec<u8>> = HashMap::with_capacity(entries.len());
    for ZipEntry { path, data } in entries {
        entry_map.insert(path, data);
    }

    let manifest_raw = entry_map.get("manifest.json").ok_or_else(|| {
        BackupError::InvalidArchive("Berkas manifest.json tidak ditemukan di dalam arsip.".to_owned())
    })?;

    let manifest: BackupManifest = serde_json::from_slice(manifest_raw).map_err(|err| {
        BackupError::InvalidArchive(format!("Isi manifest.json tidak valid: {err}"))
    })?;

    if manifest.format != "melaju-full-backup" || manifest.version != 1 {
        return Err(BackupError::InvalidArchive(
            "Format atau versi arsip backup tidak kompatibel dengan CMS ini.".to_owned(),
        ));
    }

    // Check every declared table checksum before mutating DB or disk.
    let allowed_tables: HashSet<&str> = BACKUP_TABLES.iter().copied().collect();
    for t in &manifest.tables {
        if !allowed_tables.contains(t.name.as_str()) {
            return Err(BackupError::InvalidArchive(format!(
                "Nama tabel tidak diizinkan pada manifest: {}",
                t.name
            )));
        }
        let archive_path = sanitize_archive_path(&t.archive_path)
            .map_err(|err| BackupError::InvalidArchive(err.to_string()))?;
        let payload = entry_map.get(&archive_path).ok_or_else(|| {
            BackupError::InvalidArchive(format!("Data tabel {archive_path} hilang dari arsip."))
        })?;
        let actual_sha = sha256_bytes_hex(payload);
        if actual_sha != t.sha256 {
            return Err(BackupError::InvalidArchive(format!(
                "Checksum SHA-256 tidak cocok untuk tabel {}.",
                t.name
            )));
        }
        let text = std::str::from_utf8(payload).map_err(|_| {
            BackupError::InvalidArchive(format!("Payload tabel {} bukan UTF-8 valid.", t.name))
        })?;
        let parsed: Vec<serde_json::Value> = serde_json::from_str(text).map_err(|err| {
            BackupError::InvalidArchive(format!("JSON tabel {} rusak: {err}", t.name))
        })?;
        if parsed.len() != t.row_count {
            return Err(BackupError::InvalidArchive(format!(
                "Jumlah baris tabel {} tidak sesuai manifest.",
                t.name
            )));
        }
    }

    // Check every declared media/storage file checksum before mutating DB or disk.
    for f in &manifest.files {
        let archive_path = sanitize_archive_path(&f.archive_path)
            .map_err(|err| BackupError::InvalidArchive(err.to_string()))?;
        let payload = entry_map.get(&archive_path).ok_or_else(|| {
            BackupError::InvalidArchive(format!("Berkas {archive_path} hilang dari arsip."))
        })?;
        if payload.len() as u64 != f.size_bytes {
            return Err(BackupError::InvalidArchive(format!(
                "Ukuran berkas {} tidak sesuai manifest.",
                f.relative_path
            )));
        }
        let actual_sha = sha256_bytes_hex(payload);
        if actual_sha != f.sha256 {
            return Err(BackupError::InvalidArchive(format!(
                "Checksum SHA-256 tidak cocok untuk berkas {}.",
                f.relative_path
            )));
        }
        if normalize_relative_path(&f.relative_path).is_none() {
            return Err(BackupError::InvalidArchive(format!(
                "Path relatif berkas tidak aman: {}",
                f.relative_path
            )));
        }
    }

    Ok((manifest, entry_map))
}

fn cleanup_stale_files(
    base_dir: &Path,
    keep_rel_paths: &HashSet<String>,
    skip_top_dirs: &[&str],
) -> std::io::Result<usize> {
    if !base_dir.exists() {
        return Ok(0);
    }
    let existing = scan_directory_files(base_dir, "cleanup", "files/cleanup", skip_top_dirs)?;
    let mut removed = 0_usize;
    for f in existing {
        if !keep_rel_paths.contains(&f.relative_path) {
            std::fs::remove_file(&f.disk_path)?;
            removed += 1;
        }
    }
    Ok(removed)
}

fn restore_files_group(
    manifest: &BackupManifest,
    entry_map: &HashMap<String, Vec<u8>>,
    options: RestoreOptions,
) -> laravel::Result<(usize, usize)> {
    let mut restored_files = 0_usize;
    let mut removed_stale_files = 0_usize;

    if options.restore_public_images && manifest.scope.include_public_images {
        let keep_public: HashSet<String> = manifest
            .files
            .iter()
            .filter(|f| f.group == "public_images")
            .filter_map(|f| normalize_relative_path(&f.relative_path))
            .collect();

        if options.replace_existing_files {
            removed_stale_files += cleanup_stale_files(Path::new(PUBLIC_IMAGES_DIR), &keep_public, &[])
                .map_err(|err| laravel::Error::msg(format!("Gagal membersihkan foto publik lama: {err}")))?;
        }

        for f in manifest.files.iter().filter(|f| f.group == "public_images") {
            let Some(rel) = normalize_relative_path(&f.relative_path) else {
                continue;
            };
            let Some(bytes) = entry_map.get(&f.archive_path) else {
                continue;
            };
            let dest = Path::new(PUBLIC_IMAGES_DIR).join(&rel);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).map_err(|err| {
                    laravel::Error::msg(format!("Gagal membuat folder foto {rel}: {err}"))
                })?;
            }
            std::fs::write(&dest, bytes).map_err(|err| {
                laravel::Error::msg(format!("Gagal memulihkan foto {rel}: {err}"))
            })?;
            restored_files += 1;
        }

        if let Some(manifest_file) = manifest
            .files
            .iter()
            .find(|f| f.group == "public_config" && f.relative_path == "manifest.webmanifest")
            && let Some(bytes) = entry_map.get(&manifest_file.archive_path)
        {
            std::fs::write(Path::new(PUBLIC_MANIFEST_PATH), bytes).map_err(|err| {
                laravel::Error::msg(format!("Gagal memulihkan manifest.webmanifest: {err}"))
            })?;
            restored_files += 1;
        }
    }

    if options.restore_storage_files && manifest.scope.include_storage_files {
        let keep_private: HashSet<String> = manifest
            .files
            .iter()
            .filter(|f| f.group == "storage_private")
            .filter_map(|f| normalize_relative_path(&f.relative_path))
            .collect();
        let keep_public: HashSet<String> = manifest
            .files
            .iter()
            .filter(|f| f.group == "storage_public")
            .filter_map(|f| normalize_relative_path(&f.relative_path))
            .collect();

        if options.replace_existing_files {
            removed_stale_files += cleanup_stale_files(
                Path::new(STORAGE_PRIVATE_DIR),
                &keep_private,
                &["backups"],
            )
            .map_err(|err| laravel::Error::msg(format!("Gagal membersihkan storage private lama: {err}")))?;
            removed_stale_files += cleanup_stale_files(Path::new(STORAGE_PUBLIC_DIR), &keep_public, &[])
                .map_err(|err| laravel::Error::msg(format!("Gagal membersihkan storage public lama: {err}")))?;
        }

        for f in manifest
            .files
            .iter()
            .filter(|f| f.group == "storage_private" || f.group == "storage_public")
        {
            let Some(rel) = normalize_relative_path(&f.relative_path) else {
                continue;
            };
            let Some(bytes) = entry_map.get(&f.archive_path) else {
                continue;
            };
            let base = if f.group == "storage_private" {
                STORAGE_PRIVATE_DIR
            } else {
                STORAGE_PUBLIC_DIR
            };
            let dest = Path::new(base).join(&rel);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).map_err(|err| {
                    laravel::Error::msg(format!("Gagal membuat folder storage {rel}: {err}"))
                })?;
            }
            std::fs::write(&dest, bytes).map_err(|err| {
                laravel::Error::msg(format!("Gagal memulihkan berkas storage {rel}: {err}"))
            })?;
            restored_files += 1;
        }
    }

    Ok((restored_files, removed_stale_files))
}

pub async fn restore_backup_bytes(
    zip_bytes: &[u8],
    options: RestoreOptions,
    actor_email: &str,
) -> Result<RestoreSummary, BackupError> {
    let (manifest, entry_map) = validate_and_unpack_archive(zip_bytes, options)?;

    if options.restore_database && !manifest.scope.include_database {
        return Err(BackupError::InvalidArchive(
            "Arsip backup ini tidak berisi snapshot database.".to_owned(),
        ));
    }
    if options.restore_public_images && !manifest.scope.include_public_images {
        return Err(BackupError::InvalidArchive(
            "Arsip backup ini tidak berisi foto publik.".to_owned(),
        ));
    }
    if options.restore_storage_files && !manifest.scope.include_storage_files {
        return Err(BackupError::InvalidArchive(
            "Arsip backup ini tidak berisi berkas storage unggahan.".to_owned(),
        ));
    }

    let safety = create_backup(
        BackupScope {
            include_database: true,
            include_public_images: true,
            include_storage_files: true,
        },
        Some(format!("Safety snapshot sebelum restore ({})", manifest.created_at_label)),
        actor_email,
        "pre-restore",
    )
    .await?;

    let mut restored_tables = 0_usize;
    let mut restored_rows = 0_usize;

    if options.restore_database && manifest.scope.include_database {
        let mut table_payloads: BTreeMap<&str, (usize, String)> = BTreeMap::new();
        for t in &manifest.tables {
            if let Some(bytes) = entry_map.get(&t.archive_path)
                && let Ok(text) = std::str::from_utf8(bytes)
                && let Some(&known) = BACKUP_TABLES.iter().find(|&&k| k == t.name)
            {
                table_payloads.insert(known, (t.row_count, text.to_owned()));
            }
        }

        let ordered_payloads: Vec<(&str, usize, String)> = BACKUP_TABLES
            .iter()
            .filter_map(|&table_name| {
                table_payloads
                    .get(table_name)
                    .map(|(count, json)| (table_name, *count, json.clone()))
            })
            .collect();

        db::transaction(async |tx| -> laravel::Result<()> {
            db::query!(
                tx,
                "TRUNCATE TABLE
                    participant_notifications,
                    event_reminders,
                    saved_events,
                    ticket_emails,
                    ticket_claim_audits,
                    ticket_claim_tokens,
                    registrations,
                    event_categories,
                    events,
                    tenants,
                    users
                 RESTART IDENTITY CASCADE"
            )
            .statement()
            .await?;

            for (table_name, row_count, rows_json) in &ordered_payloads {
                if *row_count > 0 {
                    insert_table_json_tx(tx, table_name, rows_json).await?;
                }
                sync_table_sequence_tx(tx, table_name).await?;
            }

            Ok(())
        })
        .await?;

        restored_tables = ordered_payloads.len();
        restored_rows = ordered_payloads.iter().map(|(_, c, _)| *c).sum();
    }

    let (restored_files, removed_stale_files) = tokio::task::spawn_blocking(move || {
        restore_files_group(&manifest, &entry_map, options)
    })
    .await
    .map_err(|err| laravel::Error::msg(format!("Tugas pemulihan berkas gagal: {err}")))??;

    Ok(RestoreSummary {
        safety_backup_filename: safety.filename,
        restored_tables,
        restored_rows,
        restored_files,
        removed_stale_files,
    })
}
