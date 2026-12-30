pub mod commands;
pub mod database;
pub mod error;
pub mod models;
pub mod repositories;
pub mod services;
pub mod utils;

#[cfg(test)]
mod tests;

use tauri::Manager;

use crate::database::connection::{initialize_database, AppPaths};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Gagal mendapatkan direktori data aplikasi: {}", e))?;
            // Ensure folder name under %APPDATA% matches SAIL-SPPD-BKAD
            let base_dir = if app_data
                .file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.eq_ignore_ascii_case("SAIL-SPPD-BKAD"))
                .unwrap_or(false)
            {
                app_data
            } else {
                app_data
                    .parent()
                    .unwrap_or(&app_data)
                    .join("SAIL-SPPD-BKAD")
            };

            let paths = AppPaths::initialize(base_dir)
                .map_err(|e| format!("Gagal inisialisasi direktori data: {}", e))?;
            let db_state = initialize_database(paths)
                .map_err(|e| format!("Gagal inisialisasi database SQLite: {}", e))?;
            app.manage(db_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Auth & Settings
            commands::auth::login,
            commands::auth::logout,
            commands::auth::get_current_user,
            commands::auth::change_password,
            commands::auth::update_profile,
            commands::auth::get_opd_settings,
            commands::auth::update_opd_settings,
            commands::auth::upload_opd_logo,
            commands::auth::remove_opd_logo,
            commands::auth::list_activity_logs,
            commands::auth::get_app_paths_info,
            // Departments
            commands::department::list_departments,
            commands::department::create_department,
            commands::department::update_department,
            commands::department::toggle_department_status,
            // Employees
            commands::employee::list_employees,
            commands::employee::get_employee,
            commands::employee::create_employee,
            commands::employee::update_employee,
            commands::employee::toggle_employee_status,
            commands::employee::get_employee_trip_history,
            // Official Trips
            commands::trip::list_trips,
            commands::trip::get_trip_detail,
            commands::trip::check_trip_overlaps,
            commands::trip::create_trip,
            commands::trip::update_trip,
            commands::trip::soft_delete_trip,
            commands::trip::restore_deleted_trip,
            // Dashboard
            commands::dashboard::get_dashboard_summary,
            // Reports & Export
            commands::report::preview_report,
            commands::report::preview_bpk_report,
            commands::report::export_report,
            // Import Excel
            commands::import::inspect_excel,
            commands::import::preview_excel_sheet,
            commands::import::preview_import,
            commands::import::commit_import,
            commands::import::generate_import_template,
            // Evidence PDF
            commands::evidence::inspect_evidence_pdf,
            commands::evidence::list_evidences,
            commands::evidence::upload_evidence,
            commands::evidence::get_evidence_pdf_data,
            commands::evidence::export_evidence_copy,
            commands::evidence::delete_evidence,
            // Backup & Restore
            commands::backup::create_backup,
            commands::backup::list_backups,
            commands::backup::validate_backup,
            commands::backup::restore_backup,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SAIL-SPPD BKAD");
}
