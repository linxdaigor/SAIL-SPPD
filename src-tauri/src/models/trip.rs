use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct TripParticipantDetailInput {
    pub employee_id: i64,
    pub sppd_number: String,
    pub sppd_date: String,
    pub tbk_number: String,
    pub tbk_date: String,
    pub daily_allowance_per_day: i64,
    pub daily_allowance: i64,
    pub ticket_transport_cost: i64,
    pub taxi_cost: i64,
    pub lodging_cost: i64,
    pub representation_cost: i64,
    pub vehicle_rental_cost: i64,
    pub other_cost: i64,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TripParticipantInfo {
    pub employee_id: i64,
    pub nip: Option<String>,
    pub name: String,
    pub name_no_title: String,
    pub position: String,
    pub grade: String,
    pub department_name: Option<String>,
    pub is_active: bool,
    pub sppd_number: String,
    pub sppd_date: String,
    pub tbk_number: String,
    pub tbk_date: String,
    pub daily_allowance_per_day: i64,
    pub daily_allowance: i64,
    pub ticket_transport_cost: i64,
    pub taxi_cost: i64,
    pub lodging_cost: i64,
    pub representation_cost: i64,
    pub vehicle_rental_cost: i64,
    pub other_cost: i64,
    pub total_paid: i64,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialTrip {
    pub id: i64,
    pub assignment_number: String,
    pub assignment_date: String,
    pub trip_type: String,
    pub destination: String,
    pub destination_institution: String,
    pub purpose: String,
    pub departure_date: String,
    pub return_date: String,
    pub duration_days: i64,
    pub notes: String,
    pub participant_count: i64,
    pub participant_names: Vec<String>,
    pub total_cost: i64,
    pub deleted_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialTripDetail {
    pub id: i64,
    pub assignment_number: String,
    pub assignment_date: String,
    pub trip_type: String,
    pub destination: String,
    pub destination_institution: String,
    pub purpose: String,
    pub departure_date: String,
    pub return_date: String,
    pub duration_days: i64,
    pub notes: String,
    pub participants: Vec<TripParticipantInfo>,
    pub deleted_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TripInput {
    pub assignment_number: String,
    pub assignment_date: String,
    pub trip_type: String,
    pub destination: String,
    #[serde(default)]
    pub destination_institution: String,
    pub purpose: String,
    pub departure_date: String,
    pub return_date: String,
    pub notes: String,
    pub participant_ids: Vec<i64>,
    #[serde(default)]
    pub participant_details: Vec<TripParticipantDetailInput>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TripFilter {
    pub search: Option<String>,
    pub trip_type: Option<String>,
    pub department_id: Option<i64>,
    pub employee_id: Option<i64>,
    pub year: Option<i32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub include_deleted: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TripOverlapWarning {
    pub employee_id: i64,
    pub employee_name: String,
    pub conflicting_trip_id: i64,
    pub conflicting_assignment_number: String,
    pub conflicting_destination: String,
    pub conflicting_departure_date: String,
    pub conflicting_return_date: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckOverlapInput {
    pub exclude_trip_id: Option<i64>,
    pub departure_date: String,
    pub return_date: String,
    pub participant_ids: Vec<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveTripResult {
    pub trip: OfficialTripDetail,
    pub overlap_warnings: Vec<TripOverlapWarning>,
}
