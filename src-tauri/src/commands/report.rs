use tauri::State;

use crate::commands::require_auth;
use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};
use crate::models::report::{BpkLampiranReportData, ExportResult, ReportFilter, ReportTableData};
use crate::repositories::{activity_repo, auth_repo, report_repo};
use crate::services::export_service;

#[tauri::command]
pub fn preview_report(
    state: State<'_, DbState>,
    filter: ReportFilter,
) -> AppResult<ReportTableData> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    report_repo::build_report_data(&conn, &filter)
}

#[tauri::command]
pub fn preview_bpk_report(
    state: State<'_, DbState>,
    filter: ReportFilter,
) -> AppResult<BpkLampiranReportData> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let opd = auth_repo::get_opd_settings(&conn)?;
    report_repo::build_bpk_report_data(&conn, &filter, &opd)
}

#[tauri::command]
pub fn export_report(
    state: State<'_, DbState>,
    filter: ReportFilter,
    format: String,
    dest_path: String,
) -> AppResult<ExportResult> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let opd = auth_repo::get_opd_settings(&conn)?;
    let report_type = filter.report_type.as_deref().unwrap_or("all_trips").trim();

    if report_type == "rekap_bpk" {
        let bpk = report_repo::build_bpk_report_data(&conn, &filter, &opd)?;
        let res = match format.trim().to_lowercase().as_str() {
            "xlsx" => export_service::export_bpk_to_xlsx(&bpk, &opd, &dest_path)?,
            "pdf" => export_service::export_bpk_to_pdfs(&bpk, &opd, &dest_path)?,
            _ => {
                return Err(AppError::Validation(
                    "Template Lampiran 8a & 8b mendukung ekspor XLSX (2 sheet) atau PDF (2 file)"
                        .to_string(),
                ))
            }
        };
        activity_repo::log_activity(
            &conn,
            Some(user_id),
            "EXPORT_REPORT",
            "reports",
            None,
            &format!(
                "Mengekspor Template Rekap Belanja Perjadin (Lampiran 8a & 8b) ke {} ({} baris)",
                res.format.to_uppercase(),
                res.row_count
            ),
        )?;
        return Ok(res);
    }

    let data = report_repo::build_report_data(&conn, &filter)?;
    let res = match format.trim().to_lowercase().as_str() {
        "xlsx" => export_service::export_to_xlsx(&data, &opd, &dest_path)?,
        "csv" => export_service::export_to_csv(&data, &dest_path)?,
        "pdf" => export_service::export_to_pdf(&data, &opd, &dest_path)?,
        _ => {
            return Err(AppError::Validation(format!(
                "Format ekspor '{}' tidak didukung (pilih xlsx, pdf, atau csv)",
                format
            )))
        }
    };

    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "EXPORT_REPORT",
        "reports",
        None,
        &format!(
            "Mengekspor '{}' ke {} ({} baris)",
            data.title,
            res.format.to_uppercase(),
            res.row_count
        ),
    )?;
    Ok(res)
}
