use std::path::Path;

use tauri::State;

use crate::commands::require_auth;
use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};
use crate::models::evidence::{
    EvidencePdfPayload, PdfFileInspection, TripEvidenceItem, UploadEvidenceInput,
};
use crate::repositories::evidence_repo;

#[tauri::command]
pub fn inspect_evidence_pdf(
    state: State<'_, DbState>,
    source_path: String,
) -> AppResult<PdfFileInspection> {
    require_auth(&state)?;
    let (file_size_bytes, file_name) =
        evidence_repo::validate_pdf_source(Path::new(source_path.trim()))?;
    Ok(PdfFileInspection {
        file_name,
        file_size_bytes,
    })
}

#[tauri::command]
pub fn list_evidences(
    state: State<'_, DbState>,
    search: Option<String>,
    trip_id: Option<i64>,
) -> AppResult<Vec<TripEvidenceItem>> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    evidence_repo::list_evidences(&conn, search.as_deref(), trip_id)
}

#[tauri::command]
pub fn upload_evidence(
    state: State<'_, DbState>,
    input: UploadEvidenceInput,
) -> AppResult<TripEvidenceItem> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    evidence_repo::upload_evidence(&conn, &state.paths.evidences_dir, &input, Some(user_id))
}

#[tauri::command]
pub fn get_evidence_pdf_data(
    state: State<'_, DbState>,
    id: i64,
) -> AppResult<EvidencePdfPayload> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    evidence_repo::get_evidence_pdf_data(&conn, id)
}

#[tauri::command]
pub fn export_evidence_copy(
    state: State<'_, DbState>,
    id: i64,
    dest_path: String,
) -> AppResult<String> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    evidence_repo::export_evidence_copy(&conn, id, &dest_path)
}

#[tauri::command]
pub fn delete_evidence(state: State<'_, DbState>, id: i64) -> AppResult<()> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    evidence_repo::delete_evidence(&conn, id, Some(user_id))
}
