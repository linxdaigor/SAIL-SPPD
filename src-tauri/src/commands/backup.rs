use std::path::PathBuf;

use tauri::State;

use crate::commands::require_auth;
use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};
use crate::models::backup::{BackupInfo, BackupValidationResult, RestoreResult};
use crate::services::backup_service;

#[tauri::command]
pub fn create_backup(
    state: State<'_, DbState>,
    dest_path: Option<String>,
) -> AppResult<BackupInfo> {
    let user_id = require_auth(&state)?;
    let target = match dest_path {
        Some(p) if !p.trim().is_empty() => PathBuf::from(p),
        _ => {
            let name = format!(
                "sail_sppd_backup_{}.sqlite",
                chrono::Local::now().format("%Y%m%d_%H%M%S")
            );
            state.paths.backups_dir.join(name)
        }
    };

    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    backup_service::create_backup(&conn, &target, Some(user_id))
}

#[tauri::command]
pub fn list_backups(state: State<'_, DbState>) -> AppResult<Vec<BackupInfo>> {
    require_auth(&state)?;
    backup_service::list_backups(&state.paths.backups_dir)
}

#[tauri::command]
pub fn validate_backup(
    state: State<'_, DbState>,
    file_path: String,
) -> AppResult<BackupValidationResult> {
    require_auth(&state)?;
    backup_service::validate_backup_file(&PathBuf::from(file_path))
}

#[tauri::command]
pub fn restore_backup(state: State<'_, DbState>, file_path: String) -> AppResult<RestoreResult> {
    let user_id = require_auth(&state)?;
    let mut conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    backup_service::restore_backup(
        &mut conn,
        &PathBuf::from(file_path),
        &state.paths.backups_dir,
        Some(user_id),
    )
}
