use chrono::{Datelike, Local, NaiveDate};

use crate::error::{AppError, AppResult};

pub fn now_iso() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

pub fn today_iso() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn parse_iso_date(input: &str, field_name: &str) -> AppResult<NaiveDate> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!(
            "{} wajib diisi",
            field_name
        )));
    }
    NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").map_err(|_| {
        AppError::Validation(format!(
            "{} harus berformat YYYY-MM-DD (nilai: '{}')",
            field_name, trimmed
        ))
    })
}

/// Flexible date parser for Excel imports (supports YYYY-MM-DD, DD/MM/YYYY, DD-MM-YYYY, etc.)
pub fn parse_flexible_date(input: &str, field_name: &str) -> AppResult<NaiveDate> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!(
            "{} wajib diisi",
            field_name
        )));
    }

    let four_digit_formats = [
        "%Y-%m-%d",
        "%d/%m/%Y",
        "%d-%m-%Y",
        "%Y/%m/%d",
        "%d.%m.%Y",
        "%m/%d/%Y",
    ];
    for fmt in four_digit_formats {
        if let Ok(d) = NaiveDate::parse_from_str(trimmed, fmt) {
            if d.year() >= 1900 {
                return Ok(d);
            }
        }
    }

    let two_digit_formats = ["%d/%m/%y", "%d-%m-%y", "%m/%d/%y"];
    for fmt in two_digit_formats {
        if let Ok(d) = NaiveDate::parse_from_str(trimmed, fmt) {
            return Ok(d);
        }
    }

    // Handle Excel serial date numbers (days since 1899-12-30)
    if let Ok(serial) = trimmed.parse::<f64>() {
        if serial > 20000.0 && serial < 100000.0 {
            if let Some(base) = NaiveDate::from_ymd_opt(1899, 12, 30) {
                let days = serial.floor() as i64;
                if let Some(d) = base.checked_add_signed(chrono::Duration::days(days)) {
                    return Ok(d);
                }
            }
        }
    }

    Err(AppError::Validation(format!(
        "Format {} tidak dikenali: '{}'. Gunakan YYYY-MM-DD atau DD/MM/YYYY.",
        field_name, trimmed
    )))
}

/// Inclusive trip duration: return_date - departure_date + 1
pub fn calculate_inclusive_days(departure: NaiveDate, return_date: NaiveDate) -> AppResult<i64> {
    if return_date < departure {
        return Err(AppError::Validation(
            "Tanggal kembali tidak boleh lebih awal daripada tanggal berangkat".to_string(),
        ));
    }
    Ok((return_date - departure).num_days() + 1)
}

pub fn format_dd_mm_yyyy(iso_date: &str) -> String {
    let trimmed = iso_date.trim();
    if trimmed.is_empty() {
        return "-".to_string();
    }
    if let Ok(d) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        d.format("%d-%m-%Y").to_string()
    } else if let Ok(d) = parse_flexible_date(trimmed, "Tanggal") {
        d.format("%d-%m-%Y").to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn format_indonesian_date(iso_date: &str) -> String {
    if let Ok(d) = NaiveDate::parse_from_str(iso_date.trim(), "%Y-%m-%d") {
        let month = match d.month() {
            1 => "Januari",
            2 => "Februari",
            3 => "Maret",
            4 => "April",
            5 => "Mei",
            6 => "Juni",
            7 => "Juli",
            8 => "Agustus",
            9 => "September",
            10 => "Oktober",
            11 => "November",
            12 => "Desember",
            _ => "",
        };
        format!("{} {} {}", d.day(), month, d.year())
    } else {
        iso_date.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inclusive_days_same_day() {
        let d = NaiveDate::from_ymd_opt(2026, 5, 10).unwrap();
        assert_eq!(calculate_inclusive_days(d, d).unwrap(), 1);
    }

    #[test]
    fn test_inclusive_days_multi_day() {
        let d1 = NaiveDate::from_ymd_opt(2026, 5, 10).unwrap();
        let d2 = NaiveDate::from_ymd_opt(2026, 5, 12).unwrap();
        assert_eq!(calculate_inclusive_days(d1, d2).unwrap(), 3);
    }

    #[test]
    fn test_return_before_departure_fails() {
        let d1 = NaiveDate::from_ymd_opt(2026, 5, 12).unwrap();
        let d2 = NaiveDate::from_ymd_opt(2026, 5, 10).unwrap();
        assert!(calculate_inclusive_days(d1, d2).is_err());
    }

    #[test]
    fn test_flexible_date_formats() {
        assert_eq!(
            parse_flexible_date("2026-03-15", "Tanggal").unwrap().to_string(),
            "2026-03-15"
        );
        assert_eq!(
            parse_flexible_date("15/03/2026", "Tanggal").unwrap().to_string(),
            "2026-03-15"
        );
        assert_eq!(
            parse_flexible_date("15-03-2026", "Tanggal").unwrap().to_string(),
            "2026-03-15"
        );
        assert_eq!(
            parse_flexible_date("03/02/26", "Tanggal").unwrap().to_string(),
            "2026-02-03"
        );
        assert_eq!(
            format_dd_mm_yyyy("2026-02-03"),
            "03-02-2026"
        );
    }
}
