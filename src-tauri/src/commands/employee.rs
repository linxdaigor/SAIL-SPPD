use tauri::State;

use crate::commands::require_auth;
use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};
use crate::models::employee::{
    Employee, EmployeeFilter, EmployeeInput, EmployeeTripHistoryItem,
};
use crate::repositories::{activity_repo, employee_repo};

#[tauri::command]
pub fn list_employees(
    state: State<'_, DbState>,
    filter: Option<EmployeeFilter>,
) -> AppResult<Vec<Employee>> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    employee_repo::list_employees(&conn, &filter.unwrap_or_default())
}

#[tauri::command]
pub fn get_employee(state: State<'_, DbState>, id: i64) -> AppResult<Employee> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    employee_repo::get_employee_by_id(&conn, id)
}

#[tauri::command]
pub fn create_employee(state: State<'_, DbState>, input: EmployeeInput) -> AppResult<Employee> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let emp = employee_repo::create_employee(&conn, &input)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "CREATE_EMPLOYEE",
        "employees",
        Some(emp.id),
        &format!("Menambahkan pegawai '{}'", emp.name),
    )?;
    Ok(emp)
}

#[tauri::command]
pub fn update_employee(
    state: State<'_, DbState>,
    id: i64,
    input: EmployeeInput,
) -> AppResult<Employee> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let emp = employee_repo::update_employee(&conn, id, &input)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "UPDATE_EMPLOYEE",
        "employees",
        Some(emp.id),
        &format!("Memperbarui data pegawai '{}'", emp.name),
    )?;
    Ok(emp)
}

#[tauri::command]
pub fn toggle_employee_status(
    state: State<'_, DbState>,
    id: i64,
    is_active: bool,
) -> AppResult<Employee> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let emp = employee_repo::toggle_employee_status(&conn, id, is_active)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "TOGGLE_EMPLOYEE_STATUS",
        "employees",
        Some(emp.id),
        &format!(
            "Mengubah status pegawai '{}' menjadi {}",
            emp.name,
            if emp.is_active { "Aktif" } else { "Nonaktif" }
        ),
    )?;
    Ok(emp)
}

#[tauri::command]
pub fn get_employee_trip_history(
    state: State<'_, DbState>,
    employee_id: i64,
) -> AppResult<Vec<EmployeeTripHistoryItem>> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    employee_repo::get_employee_trip_history(&conn, employee_id)
}
