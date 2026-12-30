use std::path::Path;
use std::time::Duration;

use rusqlite::{backup::Backup, Connection, OpenFlags};

use crate::database::migrations::run_migrations;
use crate::error::{AppError, AppResult};
use crate::models::backup::{BackupInfo, BackupValidationResult, RestoreResult};
use crate::repositories::activity_repo::log_activity;
use crate::utils::date::now_iso;

pub fn create_backup(
    live_conn: &Connection,
    dest_path: &Path,
    user_id: Option<i64>,
) -> AppResult<BackupInfo> {
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    {
        let mut dest_conn = Connection::open(dest_path)?;
        let backup = Backup::new(live_conn, &mut dest_conn)?;
        backup.run_to_completion(100, Duration::from_millis(25), None)?;
    }

    let meta = std::fs::metadata(dest_path)?;
    let file_name = dest_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "backup.sqlite".to_string());

    log_activity(
        live_conn,
        user_id,
        "BACKUP_DB",
        "database",
        None,
        &format!("Membuat backup database ke {}", dest_path.to_string_lossy()),
    )?;

    Ok(BackupInfo {
        file_path: dest_path.to_string_lossy().to_string(),
        file_name,
        size_bytes: meta.len(),
        created_at: now_iso(),
    })
}

pub fn list_backups(backups_dir: &Path) -> AppResult<Vec<BackupInfo>> {
    let mut items = Vec::new();
    if !backups_dir.exists() {
        return Ok(items);
    }

    for entry in std::fs::read_dir(backups_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_lowercase())
                .unwrap_or_default();
            if ext == "sqlite" || ext == "db" || ext == "bak" {
                let meta = entry.metadata()?;
                let modified: String = meta
                    .modified()
                    .ok()
                    .map(|t| {
                        let dt: chrono::DateTime<chrono::Local> = t.into();
                        dt.format("%Y-%m-%dT%H:%M:%S").to_string()
                    })
                    .unwrap_or_default();
                items.push(BackupInfo {
                    file_path: path.to_string_lossy().to_string(),
                    file_name: entry.file_name().to_string_lossy().to_string(),
                    size_bytes: meta.len(),
                    created_at: modified,
                });
            }
        }
    }

    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(items)
}

pub fn validate_backup_file(file_path: &Path) -> AppResult<BackupValidationResult> {
    if !file_path.exists() {
        return Err(AppError::NotFound(
            "File backup tidak ditemukan".to_string(),
        ));
    }
    let meta = std::fs::metadata(file_path)?;
    let path_str = file_path.to_string_lossy().to_string();

    let conn = match Connection::open_with_flags(
        file_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) {
        Ok(c) => c,
        Err(e) => {
            return Ok(BackupValidationResult {
                valid: false,
                file_path: path_str,
                size_bytes: meta.len(),
                employee_count: 0,
                department_count: 0,
                trip_count: 0,
                message: format!("File bukan database SQLite yang valid: {}", e),
            });
        }
    };

    let integrity: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .unwrap_or_else(|_| "error".to_string());
    if integrity.to_lowercase() != "ok" {
        return Ok(BackupValidationResult {
            valid: false,
            file_path: path_str,
            size_bytes: meta.len(),
            employee_count: 0,
            department_count: 0,
            trip_count: 0,
            message: format!("Pemeriksaan integritas SQLite gagal: {}", integrity),
        });
    }

    let required_tables = [
        "users",
        "opd_settings",
        "departments",
        "employees",
        "official_trips",
        "trip_participants",
    ];
    for tbl in required_tables {
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
                [tbl],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if !exists {
            return Ok(BackupValidationResult {
                valid: false,
                file_path: path_str,
                size_bytes: meta.len(),
                employee_count: 0,
                department_count: 0,
                trip_count: 0,
                message: format!(
                    "Struktur tabel '{}' tidak ditemukan pada file backup",
                    tbl
                ),
            });
        }
    }

    let employee_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM employees", [], |r| r.get(0))
        .unwrap_or(0);
    let department_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM departments", [], |r| r.get(0))
        .unwrap_or(0);
    let trip_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM official_trips WHERE deleted_at IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    Ok(BackupValidationResult {
        valid: true,
        file_path: path_str,
        size_bytes: meta.len(),
        employee_count,
        department_count,
        trip_count,
        message: "File backup valid dan siap untuk direstore.".to_string(),
    })
}

pub fn restore_backup(
    live_conn: &mut Connection,
    source_path: &Path,
    backups_dir: &Path,
    user_id: Option<i64>,
) -> AppResult<RestoreResult> {
    let validation = validate_backup_file(source_path)?;
    if !validation.valid {
        return Err(AppError::Validation(validation.message));
    }

    // Create mandatory safety snapshot before overwriting current database
    let safety_name = format!(
        "pre_restore_{}.sqlite",
        chrono::Local::now().format("%Y%m%d_%H%M%S")
    );
    let safety_path = backups_dir.join(safety_name);
    if let Some(parent) = safety_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    {
        let mut safety_conn = Connection::open(&safety_path)?;
        let safety_bk = Backup::new(live_conn, &mut safety_conn)?;
        safety_bk.run_to_completion(100, Duration::from_millis(25), None)?;
    }

    // Safely overwrite live database using SQLite online backup API
    {
        let src_conn = Connection::open_with_flags(
            source_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        let restore_bk = Backup::new(&src_conn, live_conn)?;
        restore_bk.run_to_completion(100, Duration::from_millis(25), None)?;
    }

    live_conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    run_migrations(live_conn)?;

    let employee_count: i64 =
        live_conn.query_row("SELECT COUNT(*) FROM employees", [], |r| r.get(0))?;
    let trip_count: i64 = live_conn.query_row(
        "SELECT COUNT(*) FROM official_trips WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;

    log_activity(
        live_conn,
        user_id,
        "RESTORE_DB",
        "database",
        None,
        &format!(
            "Restore database dari {} (backup pengaman: {})",
            source_path.to_string_lossy(),
            safety_path.to_string_lossy()
        ),
    )?;

    Ok(RestoreResult {
        restored_from: source_path.to_string_lossy().to_string(),
        safety_backup_path: safety_path.to_string_lossy().to_string(),
        employee_count,
        trip_count,
    })
}
