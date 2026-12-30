use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcelWorkbookInfo {
    pub file_path: String,
    pub sheet_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcelSheetPreview {
    pub sheet_name: String,
    pub headers: Vec<String>,
    pub sample_rows: Vec<Vec<String>>,
    pub total_rows: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportColumnMapping {
    pub mode: String, // "employees" or "trips"
    pub sheet_name: String,
    pub mapping: HashMap<String, Option<String>>,
    pub resolutions: Option<HashMap<String, i64>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRowError {
    pub row_number: usize,
    pub field: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AmbiguousEmployeeMatch {
    pub row_number: usize,
    pub input_name: String,
    pub candidates: Vec<AmbiguousCandidate>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AmbiguousCandidate {
    pub employee_id: i64,
    pub name: String,
    pub nip: Option<String>,
    pub position: String,
    pub department_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreviewItem {
    pub row_number: usize,
    pub summary: String,
    pub status: String, // "valid" | "error" | "ambiguous"
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreviewResult {
    pub mode: String,
    pub total_rows: usize,
    pub valid_count: usize,
    pub error_count: usize,
    pub ambiguous_count: usize,
    pub preview_items: Vec<ImportPreviewItem>,
    pub errors: Vec<ImportRowError>,
    pub ambiguous_matches: Vec<AmbiguousEmployeeMatch>,
    pub grouped_trip_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCommitResult {
    pub mode: String,
    pub imported_count: usize,
    pub participant_links_created: usize,
    pub error_report_path: Option<String>,
}
