use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Kesalahan database: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Kesalahan I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("Validasi gagal: {0}")]
    Validation(String),

    #[error("Data tidak ditemukan: {0}")]
    NotFound(String),

    #[error("Duplikasi data: {0}")]
    Conflict(String),

    #[error("Autentikasi gagal: {0}")]
    Unauthorized(String),

    #[error("Kesalahan file Excel: {0}")]
    Excel(String),

    #[error("Kesalahan ekspor: {0}")]
    Export(String),

    #[error("Kesalahan internal: {0}")]
    Internal(String),
}

#[derive(Debug, Serialize)]
struct ErrorPayload {
    code: &'static str,
    message: String,
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let code = match self {
            AppError::Database(_) => "DATABASE_ERROR",
            AppError::Io(_) => "IO_ERROR",
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::Conflict(_) => "CONFLICT",
            AppError::Unauthorized(_) => "UNAUTHORIZED",
            AppError::Excel(_) => "EXCEL_ERROR",
            AppError::Export(_) => "EXPORT_ERROR",
            AppError::Internal(_) => "INTERNAL_ERROR",
        };
        let payload = ErrorPayload {
            code,
            message: self.to_string(),
        };
        payload.serialize(serializer)
    }
}

pub type AppResult<T> = Result<T, AppError>;
