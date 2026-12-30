use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyTripStat {
    pub month: u32,
    pub label: String,
    pub total_trips: i64,
    pub dalam_daerah: i64,
    pub luar_daerah: i64,
    pub total_participations: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TripTypeBreakdown {
    pub dalam_daerah: i64,
    pub luar_daerah: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopEmployeeStat {
    pub employee_id: i64,
    pub nip: Option<String>,
    pub name: String,
    pub position: String,
    pub department_name: Option<String>,
    pub trip_count: i64,
    pub dalam_daerah_count: i64,
    pub luar_daerah_count: i64,
    pub total_days: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepartmentStat {
    pub department_id: Option<i64>,
    pub department_name: String,
    pub active_employees: i64,
    pub participations: i64,
    pub dalam_daerah_count: i64,
    pub luar_daerah_count: i64,
    pub total_days: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeTripRecapStat {
    pub employee_id: i64,
    pub nip: Option<String>,
    pub name: String,
    pub position: String,
    pub department_name: Option<String>,
    pub is_active: bool,
    pub dalam_daerah_count: i64,
    pub luar_daerah_count: i64,
    pub total_trips: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentTripItem {
    pub id: i64,
    pub assignment_number: String,
    pub assignment_date: String,
    pub trip_type: String,
    pub destination: String,
    pub departure_date: String,
    pub return_date: String,
    pub duration_days: i64,
    pub participant_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub year: i32,
    pub employee_id: Option<i64>,
    pub active_employees: i64,
    pub total_trips: i64,
    pub total_participations: i64,
    pub total_employee_days: i64,
    pub current_year_trips: i64,
    pub type_breakdown: TripTypeBreakdown,
    pub monthly_stats: Vec<MonthlyTripStat>,
    pub top_employees: Vec<TopEmployeeStat>,
    pub employee_recap: Vec<EmployeeTripRecapStat>,
    pub department_stats: Vec<DepartmentStat>,
    pub recent_trips: Vec<RecentTripItem>,
}
