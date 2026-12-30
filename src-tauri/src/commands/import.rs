use tauri::State;

use crate::commands::require_auth;
use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};
use crate::models::import::{
    ExcelSheetPreview, ExcelWorkbookInfo, ImportColumnMapping, ImportCommitResult,
    ImportPreviewResult,
};
use crate::services::import_service;

#[tauri::command]
pub fn inspect_excel(state: State<'_, DbState>, file_path: String) -> AppResult<ExcelWorkbookInfo> {
    require_auth(&state)?;
    import_service::inspect_workbook(&file_path)
}

#[tauri::command]
pub fn preview_excel_sheet(
    state: State<'_, DbState>,
    file_path: String,
    sheet_name: String,
) -> AppResult<ExcelSheetPreview> {
    require_auth(&state)?;
    import_service::preview_sheet(&file_path, &sheet_name)
}

#[tauri::command]
pub fn preview_import(
    state: State<'_, DbState>,
    file_path: String,
    config: ImportColumnMapping,
) -> AppResult<ImportPreviewResult> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    import_service::preview_import(&conn, &file_path, &config)
}

#[tauri::command]
pub fn commit_import(
    state: State<'_, DbState>,
    file_path: String,
    config: ImportColumnMapping,
) -> AppResult<ImportCommitResult> {
    let user_id = require_auth(&state)?;
    let mut conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    import_service::commit_import(
        &mut conn,
        &file_path,
        &config,
        Some(user_id),
        &state.paths.imports_dir,
    )
}

#[tauri::command]
pub fn generate_import_template(
    state: State<'_, DbState>,
    mode: String,
    dest_path: String,
) -> AppResult<String> {
    require_auth(&state)?;
    import_service::generate_import_template(&mode, &dest_path)
}
