use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TripEvidenceItem {
    pub id: i64,
    pub official_trip_id: Option<i64>,
    pub assignment_number: Option<String>,
    pub destination: Option<String>,
    pub departure_date: Option<String>,
    pub return_date: Option<String>,
    pub title: String,
    pub original_file_name: String,
    pub file_size_bytes: u64,
    pub notes: String,
    pub uploaded_by_name: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadEvidenceInput {
    pub official_trip_id: Option<i64>,
    pub title: String,
    pub source_path: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidencePdfPayload {
    pub id: i64,
    pub title: String,
    pub original_file_name: String,
    pub file_size_bytes: u64,
    pub data_base64: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfFileInspection {
    pub file_name: String,
    pub file_size_bytes: u64,
}
