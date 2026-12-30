use tauri::State;

use crate::commands::require_auth;
use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};
use crate::models::dashboard::DashboardSummary;
use crate::repositories::dashboard_repo;

#[tauri::command]
pub fn get_dashboard_summary(
    state: State<'_, DbState>,
    year: Option<i32>,
    employee_id: Option<i64>,
) -> AppResult<DashboardSummary> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    dashboard_repo::get_dashboard_summary(&conn, year, employee_id)
}
