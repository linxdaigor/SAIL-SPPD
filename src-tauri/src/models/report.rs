use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportType {
    AllTrips,
    DalamDaerah,
    LuarDaerah,
    EmployeeHistory,
    DepartmentRecap,
    MonthlyRecap,
    YearlyRecap,
    EmployeeTripCount,
    EmployeeTotalDays,
    RekapBpk,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportFilter {
    pub report_type: Option<String>,
    pub year: Option<i32>,
    pub trip_type: Option<String>,
    pub employee_id: Option<i64>,
    pub department_id: Option<i64>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportTableData {
    pub title: String,
    pub period_label: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub total_rows: usize,
    pub dalam_daerah_total: i64,
    pub luar_daerah_total: i64,
    pub total_trips_summary: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BpkLampiran8aRow {
    pub no: usize,
    pub name_no_title: String,
    pub nip: String,
    pub position: String,
    pub grade: String,
    pub purpose: String,
    pub department_name: String,
    pub sppd_number: String,
    pub sppd_date: String,
    pub destination: String,
    pub destination_institution: String,
    pub departure_date: String,
    pub return_date: String,
    pub duration_days: i64,
    pub tbk_number: String,
    pub tbk_date: String,
    pub total_paid: i64,
    pub daily_allowance: i64,
    pub ticket_transport_cost: i64,
    pub taxi_cost: i64,
    pub lodging_cost: i64,
    pub representation_cost: i64,
    pub vehicle_rental_cost: i64,
    pub hotel_name: String,
    pub hotel_bill_number: String,
    pub hotel_room_number: String,
    pub hotel_checkin_date: String,
    pub hotel_checkout_date: String,
    pub dep_carrier: String,
    pub dep_ticket_number: String,
    pub dep_flight_number: String,
    pub dep_time: String,
    pub dep_seat_number: String,
    pub dep_date: String,
    pub dep_origin: String,
    pub dep_destination: String,
    pub dep_price: i64,
    pub ret_carrier: String,
    pub ret_ticket_number: String,
    pub ret_flight_number: String,
    pub ret_time: String,
    pub ret_seat_number: String,
    pub ret_date: String,
    pub ret_origin: String,
    pub ret_destination: String,
    pub ret_price: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BpkLampiran8bRow {
    pub no: usize,
    pub name_no_title: String,
    pub nip: String,
    pub position: String,
    pub grade: String,
    pub purpose: String,
    pub sppd_number: String,
    pub sppd_date: String,
    pub destination: String,
    pub departure_date: String,
    pub return_date: String,
    pub duration_days: i64,
    pub tbk_number: String,
    pub tbk_date: String,
    pub total_paid: i64,
    pub daily_allowance_per_day: i64,
    pub daily_allowance: i64,
    pub ticket_transport_cost: i64,
    pub other_cost: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BpkLampiranReportData {
    pub year_label: String,
    pub opd_name: String,
    pub period_label: String,
    pub luar_daerah_rows: Vec<BpkLampiran8aRow>,
    pub luar_daerah_total: i64,
    pub lra_luar_daerah: i64,
    pub selisih_luar_daerah: i64,
    pub dalam_daerah_rows: Vec<BpkLampiran8bRow>,
    pub dalam_daerah_total: i64,
    pub lra_dalam_daerah: i64,
    pub selisih_dalam_daerah: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub file_path: String,
    pub extra_paths: Vec<String>,
    pub format: String,
    pub row_count: usize,
}
