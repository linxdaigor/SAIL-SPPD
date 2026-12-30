use tauri::State;

use crate::commands::require_auth;
use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};
use crate::models::trip::{
    CheckOverlapInput, OfficialTrip, OfficialTripDetail, SaveTripResult, TripFilter, TripInput,
    TripOverlapWarning,
};
use crate::repositories::{activity_repo, trip_repo};

#[tauri::command]
pub fn list_trips(
    state: State<'_, DbState>,
    filter: Option<TripFilter>,
) -> AppResult<Vec<OfficialTrip>> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    trip_repo::list_trips(&conn, &filter.unwrap_or_default())
}

#[tauri::command]
pub fn get_trip_detail(state: State<'_, DbState>, id: i64) -> AppResult<OfficialTripDetail> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    trip_repo::get_trip_detail(&conn, id)
}

#[tauri::command]
pub fn check_trip_overlaps(
    state: State<'_, DbState>,
    input: CheckOverlapInput,
) -> AppResult<Vec<TripOverlapWarning>> {
    require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    trip_repo::check_trip_overlaps(&conn, &input)
}

#[tauri::command]
pub fn create_trip(state: State<'_, DbState>, input: TripInput) -> AppResult<SaveTripResult> {
    let user_id = require_auth(&state)?;
    let mut conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let res = trip_repo::create_trip(&mut conn, &input, Some(user_id))?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "CREATE_TRIP",
        "official_trips",
        Some(res.trip.id),
        &format!(
            "Mencatat surat tugas '{}' ke {} ({} peserta)",
            res.trip.assignment_number,
            res.trip.destination,
            res.trip.participants.len()
        ),
    )?;
    Ok(res)
}

#[tauri::command]
pub fn update_trip(
    state: State<'_, DbState>,
    id: i64,
    input: TripInput,
) -> AppResult<SaveTripResult> {
    let user_id = require_auth(&state)?;
    let mut conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let res = trip_repo::update_trip(&mut conn, id, &input)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "UPDATE_TRIP",
        "official_trips",
        Some(res.trip.id),
        &format!(
            "Memperbarui surat tugas '{}' ({} peserta)",
            res.trip.assignment_number,
            res.trip.participants.len()
        ),
    )?;
    Ok(res)
}

#[tauri::command]
pub fn soft_delete_trip(state: State<'_, DbState>, id: i64) -> AppResult<()> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let number = trip_repo::soft_delete_trip(&conn, id)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "SOFT_DELETE_TRIP",
        "official_trips",
        Some(id),
        &format!("Menghapus (soft delete) surat tugas '{}'", number),
    )?;
    Ok(())
}

#[tauri::command]
pub fn restore_deleted_trip(state: State<'_, DbState>, id: i64) -> AppResult<OfficialTripDetail> {
    let user_id = require_auth(&state)?;
    let conn = state
        .conn
        .lock()
        .map_err(|_| AppError::Internal("Database lock error".to_string()))?;
    let detail = trip_repo::restore_deleted_trip(&conn, id)?;
    activity_repo::log_activity(
        &conn,
        Some(user_id),
        "RESTORE_TRIP",
        "official_trips",
        Some(id),
        &format!("Memulihkan surat tugas '{}'", detail.assignment_number),
    )?;
    Ok(detail)
}
