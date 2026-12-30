use tauri::State;

use crate::commands::require_auth;
use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};
use crate::models::department::{Department, DepartmentFilter, DepartmentInput};
use crate::repositories::{activity_repo, department_repo};

#[tauri::command]
pub fn list_departments(
    state: State<'_, DbState>,
    filter: Option<DepartmentFilter>,
) -> AppResult<Vec<Department>> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    department_repo::list_departments(&conn, &filter.unwrap_or_default())
}

#[tauri::command]
pub fn create_department(
    state: State<'_, DbState>,
    input: DepartmentInput,
) -> AppResult<Department> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let dept = department_repo::create_department(&conn, &input)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "CREATE_DEPARTMENT",
        "departments",
        Some(dept.id),
        &format!("Menambahkan bidang '{}'", dept.name),
    )?;
    Ok(dept)
}

#[tauri::command]
pub fn update_department(
    state: State<'_, DbState>,
    id: i64,
    input: DepartmentInput,
) -> AppResult<Department> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let dept = department_repo::update_department(&conn, id, &input)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "UPDATE_DEPARTMENT",
        "departments",
        Some(dept.id),
        &format!("Memperbarui bidang '{}'", dept.name),
    )?;
    Ok(dept)
}

#[tauri::command]
pub fn toggle_department_status(
    state: State<'_, DbState>,
    id: i64,
    is_active: bool,
) -> AppResult<Department> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let dept = department_repo::toggle_department_status(&conn, id, is_active)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "TOGGLE_DEPARTMENT_STATUS",
        "departments",
        Some(dept.id),
        &format!(
            "Mengubah status bidang '{}' menjadi {}",
            dept.name,
            if dept.is_active { "Aktif" } else { "Nonaktif" }
        ),
    )?;
    Ok(dept)
}
