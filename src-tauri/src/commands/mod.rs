pub mod auth;
pub mod backup;
pub mod dashboard;
pub mod department;
pub mod employee;
pub mod evidence;
pub mod import;
pub mod report;
pub mod trip;

use crate::database::connection::DbState;
use crate::error::{AppError, AppResult};

pub fn require_auth(state: &DbState) -> AppResult<i64> {
    let guard = state
        .current_user_id
        .lock()
        .map_err(|_| AppError::Internal("Gagal membaca sesi pengguna".to_string()))?;
    guard.ok_or_else(|| {
        AppError::Unauthorized("Silakan login terlebih dahulu".to_string())
    })
}
