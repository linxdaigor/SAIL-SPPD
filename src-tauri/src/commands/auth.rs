use std::path::Path;

use serde::Serialize;
use tauri::State;

use crate::commands::require_auth;
use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};
use crate::models::auth::{
    ActivityLogItem, ChangePasswordInput, LoginInput, OpdSettings, UpdateOpdSettingsInput,
    UpdateProfileInput, UserInfo,
};
use crate::repositories::{activity_repo, auth_repo};
use crate::utils::password::{hash_password, verify_password};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPathsInfo {
    pub base_dir: String,
    pub db_path: String,
    pub backups_dir: String,
    pub exports_dir: String,
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn attach_logo_data_url(mut settings: OpdSettings) -> OpdSettings {
    if let Some(ref path_str) = settings.logo_path {
        let p = Path::new(path_str);
        if p.exists() {
            if let Ok(bytes) = std::fs::read(p) {
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_lowercase())
                    .unwrap_or_else(|| "png".to_string());
                let mime = match ext.as_str() {
                    "jpg" | "jpeg" => "image/jpeg",
                    "webp" => "image/webp",
                    _ => "image/png",
                };
                settings.logo_data_url =
                    Some(format!("data:{};base64,{}", mime, encode_base64(&bytes)));
            }
        }
    }
    settings
}

#[tauri::command]
pub fn login(state: State<'_, DbState>, input: LoginInput) -> AppResult<UserInfo> {
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;

    let Some(record) = auth_repo::find_user_by_username(&conn, &input.username)? else {
        return Err(AppError::Unauthorized(
            "Username atau password salah".to_string(),
        ));
    };

    if !record.user.is_active {
        return Err(AppError::Unauthorized(
            "Akun operator sedang dinonaktifkan".to_string(),
        ));
    }

    if !verify_password(&input.password, &record.password_hash) {
        return Err(AppError::Unauthorized(
            "Username atau password salah".to_string(),
        ));
    }

    {
        let mut guard = state
            .current_user_id
            .lock()
            .map_err(|_| AppError::Internal("Session lock error".to_string()))?;
        *guard = Some(record.user.id);
    }

    activity_repo::log_activity(
        &conn,
        Some(record.user.id),
        "LOGIN",
        "users",
        Some(record.user.id),
        &format!("Operator '{}' login ke aplikasi", record.user.username),
    )?;

    Ok(record.user)
}

#[tauri::command]
pub fn logout(state: State<'_, DbState>) -> AppResult<()> {
    let mut guard = state
        .current_user_id
        .lock()
        .map_err(|_| AppError::Internal("Session lock error".to_string()))?;
    *guard = None;
    Ok(())
}

#[tauri::command]
pub fn get_current_user(state: State<'_, DbState>) -> AppResult<Option<UserInfo>> {
    let uid = {
        let guard = state
            .current_user_id
            .lock()
            .map_err(|_| AppError::Internal("Session lock error".to_string()))?;
        *guard
    };
    let Some(user_id) = uid else {
        return Ok(None);
    };
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    Ok(auth_repo::find_user_by_id(&conn, user_id)?.map(|r| r.user))
}

#[tauri::command]
pub fn change_password(state: State<'_, DbState>, input: ChangePasswordInput) -> AppResult<()> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let record = auth_repo::find_user_by_id(&conn, user_id)?
        .ok_or_else(|| AppError::NotFound("Akun operator tidak ditemukan".to_string()))?;

    if !verify_password(&input.current_password, &record.password_hash) {
        return Err(AppError::Validation(
            "Password saat ini tidak sesuai".to_string(),
        ));
    }

    let new_hash = hash_password(&input.new_password)?;
    auth_repo::update_user_password(&conn, user_id, &new_hash)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "CHANGE_PASSWORD",
        "users",
        Some(user_id),
        "Operator mengubah password akun",
    )?;
    Ok(())
}

#[tauri::command]
pub fn update_profile(state: State<'_, DbState>, input: UpdateProfileInput) -> AppResult<UserInfo> {
    let user_id = require_auth(&state)?;
    if input.username.trim().is_empty() || input.full_name.trim().is_empty() {
        return Err(AppError::Validation(
            "Username dan nama lengkap wajib diisi".to_string(),
        ));
    }
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let user = auth_repo::update_user_profile(&conn, user_id, &input.username, &input.full_name)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "UPDATE_PROFILE",
        "users",
        Some(user_id),
        &format!("Memperbarui profil operator ({})", user.username),
    )?;
    Ok(user)
}

#[tauri::command]
pub fn get_opd_settings(state: State<'_, DbState>) -> AppResult<OpdSettings> {
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let settings = auth_repo::get_opd_settings(&conn)?;
    Ok(attach_logo_data_url(settings))
}

#[tauri::command]
pub fn update_opd_settings(
    state: State<'_, DbState>,
    input: UpdateOpdSettingsInput,
) -> AppResult<OpdSettings> {
    let user_id = require_auth(&state)?;
    if input.opd_name.trim().is_empty() {
        return Err(AppError::Validation("Nama OPD wajib diisi".to_string()));
    }
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let settings = auth_repo::update_opd_settings(&conn, &input)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "UPDATE_OPD_SETTINGS",
        "opd_settings",
        Some(1),
        "Memperbarui pengaturan identitas OPD dan pejabat penandatangan",
    )?;
    Ok(attach_logo_data_url(settings))
}

#[tauri::command]
pub fn upload_opd_logo(state: State<'_, DbState>, source_path: String) -> AppResult<OpdSettings> {
    let user_id = require_auth(&state)?;
    let src = Path::new(&source_path);
    if !src.exists() {
        return Err(AppError::NotFound("File logo tidak ditemukan".to_string()));
    }
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    if ext != "png" && ext != "jpg" && ext != "jpeg" {
        return Err(AppError::Validation(
            "Logo OPD harus berformat PNG atau JPG/JPEG".to_string(),
        ));
    }

    let dest_path = state.paths.config_dir.join(format!("opd_logo.{}", ext));
    std::fs::copy(src, &dest_path)?;

    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let dest_str = dest_path.to_string_lossy().to_string();
    let settings = auth_repo::update_opd_logo_path(&conn, Some(&dest_str))?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "UPLOAD_OPD_LOGO",
        "opd_settings",
        Some(1),
        "Mengunggah logo OPD",
    )?;
    Ok(attach_logo_data_url(settings))
}

#[tauri::command]
pub fn remove_opd_logo(state: State<'_, DbState>) -> AppResult<OpdSettings> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let current = auth_repo::get_opd_settings(&conn)?;
    if let Some(ref lp) = current.logo_path {
        let p = Path::new(lp);
        if p.exists() {
            let _ = std::fs::remove_file(p);
        }
    }
    let settings = auth_repo::update_opd_logo_path(&conn, None)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "REMOVE_OPD_LOGO",
        "opd_settings",
        Some(1),
        "Menghapus logo OPD",
    )?;
    Ok(attach_logo_data_url(settings))
}

#[tauri::command]
pub fn list_activity_logs(
    state: State<'_, DbState>,
    limit: Option<i64>,
) -> AppResult<Vec<ActivityLogItem>> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    activity_repo::list_activity_logs(&conn, limit.unwrap_or(50))
}

#[tauri::command]
pub fn get_app_paths_info(state: State<'_, DbState>) -> AppResult<AppPathsInfo> {
    require_auth(&state)?;
    Ok(AppPathsInfo {
        base_dir: state.paths.base_dir.to_string_lossy().to_string(),
        db_path: state.paths.db_path.to_string_lossy().to_string(),
        backups_dir: state.paths.backups_dir.to_string_lossy().to_string(),
        exports_dir: state.paths.exports_dir.to_string_lossy().to_string(),
    })
}
