use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Employee {
    pub id: i64,
    pub nip: Option<String>,
    pub name: String,
    pub name_no_title: String,
    pub position: String,
    pub rank: String,
    pub grade: String,
    pub department_id: Option<i64>,
    pub department_name: Option<String>,
    pub is_active: bool,
    pub trip_count: i64,
    pub dalam_daerah_count: i64,
    pub luar_daerah_count: i64,
    pub total_days: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeInput {
    pub nip: Option<String>,
    pub name: String,
    #[serde(default)]
    pub name_no_title: String,
    pub position: String,
    pub rank: String,
    pub grade: String,
    pub department_id: Option<i64>,
    pub is_active: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeFilter {
    pub search: Option<String>,
    pub department_id: Option<i64>,
    pub active_only: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeTripHistoryItem {
    pub trip_id: i64,
    pub assignment_number: String,
    pub assignment_date: String,
    pub trip_type: String,
    pub destination: String,
    pub purpose: String,
    pub departure_date: String,
    pub return_date: String,
    pub duration_days: i64,
}
