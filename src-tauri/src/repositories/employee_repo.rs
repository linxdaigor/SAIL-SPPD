use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{AppError, AppResult};
use crate::models::employee::{
    Employee, EmployeeFilter, EmployeeInput, EmployeeTripHistoryItem,
};
use crate::utils::date::now_iso;

fn normalize_nip(nip: &Option<String>) -> Option<String> {
    nip.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

pub fn list_employees(conn: &Connection, filter: &EmployeeFilter) -> AppResult<Vec<Employee>> {
    let search = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let active_only = filter.active_only.unwrap_or(false);

    let mut stmt = conn.prepare(
        "SELECT e.id, e.nip, e.name, e.name_no_title, e.position, e.rank, e.grade,
                e.department_id, d.name AS department_name, e.is_active,
                COALESCE(COUNT(ot.id), 0) AS trip_count,
                COALESCE(SUM(CASE WHEN ot.trip_type = 'dalam_daerah' THEN 1 ELSE 0 END), 0) AS dalam_daerah_count,
                COALESCE(SUM(CASE WHEN ot.trip_type = 'luar_daerah' THEN 1 ELSE 0 END), 0) AS luar_daerah_count,
                COALESCE(SUM(ot.duration_days), 0) AS total_days,
                e.created_at, e.updated_at
         FROM employees e
         LEFT JOIN departments d ON d.id = e.department_id
         LEFT JOIN trip_participants tp ON tp.employee_id = e.id
         LEFT JOIN official_trips ot ON ot.id = tp.official_trip_id AND ot.deleted_at IS NULL
         WHERE (?1 IS NULL OR LOWER(e.name) LIKE ?1 OR LOWER(e.name_no_title) LIKE ?1 OR LOWER(COALESCE(e.nip, '')) LIKE ?1 OR LOWER(e.position) LIKE ?1)
           AND (?2 IS NULL OR e.department_id = ?2)
           AND (?3 = 0 OR e.is_active = 1)
         GROUP BY e.id
         ORDER BY e.is_active DESC, e.name ASC",
    )?;

    let rows = stmt.query_map(
        params![search, filter.department_id, if active_only { 1 } else { 0 }],
        |r| {
            Ok(Employee {
                id: r.get(0)?,
                nip: r.get(1)?,
                name: r.get(2)?,
                name_no_title: r.get(3)?,
                position: r.get(4)?,
                rank: r.get(5)?,
                grade: r.get(6)?,
                department_id: r.get(7)?,
                department_name: r.get(8)?,
                is_active: r.get::<_, i64>(9)? != 0,
                trip_count: r.get(10)?,
                dalam_daerah_count: r.get(11)?,
                luar_daerah_count: r.get(12)?,
                total_days: r.get(13)?,
                created_at: r.get(14)?,
                updated_at: r.get(15)?,
            })
        },
    )?;

    let mut items = Vec::new();
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}

pub fn get_employee_by_id(conn: &Connection, id: i64) -> AppResult<Employee> {
    conn.query_row(
        "SELECT e.id, e.nip, e.name, e.name_no_title, e.position, e.rank, e.grade,
                e.department_id, d.name AS department_name, e.is_active,
                COALESCE(COUNT(ot.id), 0) AS trip_count,
                COALESCE(SUM(CASE WHEN ot.trip_type = 'dalam_daerah' THEN 1 ELSE 0 END), 0) AS dalam_daerah_count,
                COALESCE(SUM(CASE WHEN ot.trip_type = 'luar_daerah' THEN 1 ELSE 0 END), 0) AS luar_daerah_count,
                COALESCE(SUM(ot.duration_days), 0) AS total_days,
                e.created_at, e.updated_at
         FROM employees e
         LEFT JOIN departments d ON d.id = e.department_id
         LEFT JOIN trip_participants tp ON tp.employee_id = e.id
         LEFT JOIN official_trips ot ON ot.id = tp.official_trip_id AND ot.deleted_at IS NULL
         WHERE e.id = ?1
         GROUP BY e.id",
        params![id],
        |r| {
            Ok(Employee {
                id: r.get(0)?,
                nip: r.get(1)?,
                name: r.get(2)?,
                name_no_title: r.get(3)?,
                position: r.get(4)?,
                rank: r.get(5)?,
                grade: r.get(6)?,
                department_id: r.get(7)?,
                department_name: r.get(8)?,
                is_active: r.get::<_, i64>(9)? != 0,
                trip_count: r.get(10)?,
                dalam_daerah_count: r.get(11)?,
                luar_daerah_count: r.get(12)?,
                total_days: r.get(13)?,
                created_at: r.get(14)?,
                updated_at: r.get(15)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound("Pegawai tidak ditemukan".to_string()))
}

pub fn find_employee_id_by_nip(conn: &Connection, nip: &str) -> AppResult<Option<i64>> {
    conn.query_row(
        "SELECT id FROM employees WHERE TRIM(nip) = TRIM(?1)",
        params![nip],
        |r| r.get(0),
    )
    .optional()
    .map_err(Into::into)
}

pub fn create_employee(conn: &Connection, input: &EmployeeInput) -> AppResult<Employee> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("Nama pegawai wajib diisi".to_string()));
    }
    let nip = normalize_nip(&input.nip);
    if let Some(ref nip_val) = nip {
        if find_employee_id_by_nip(conn, nip_val)?.is_some() {
            return Err(AppError::Conflict(format!(
                "NIP '{}' sudah terdaftar pada pegawai lain",
                nip_val
            )));
        }
    }

    let name_no_title = if input.name_no_title.trim().is_empty() {
        name.to_string()
    } else {
        input.name_no_title.trim().to_string()
    };
    let now = now_iso();
    conn.execute(
        "INSERT INTO employees (nip, name, name_no_title, position, rank, grade, department_id, is_active, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![
            nip,
            name,
            name_no_title,
            input.position.trim(),
            input.rank.trim(),
            input.grade.trim(),
            input.department_id,
            if input.is_active { 1 } else { 0 },
            now
        ],
    )?;
    let id = conn.last_insert_rowid();
    get_employee_by_id(conn, id)
}

pub fn update_employee(
    conn: &Connection,
    id: i64,
    input: &EmployeeInput,
) -> AppResult<Employee> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("Nama pegawai wajib diisi".to_string()));
    }
    let nip = normalize_nip(&input.nip);
    if let Some(ref nip_val) = nip {
        if let Some(existing_id) = find_employee_id_by_nip(conn, nip_val)? {
            if existing_id != id {
                return Err(AppError::Conflict(format!(
                    "NIP '{}' sudah terdaftar pada pegawai lain",
                    nip_val
                )));
            }
        }
    }

    let name_no_title = if input.name_no_title.trim().is_empty() {
        name.to_string()
    } else {
        input.name_no_title.trim().to_string()
    };
    let now = now_iso();
    let changed = conn.execute(
        "UPDATE employees
         SET nip = ?1, name = ?2, name_no_title = ?3, position = ?4, rank = ?5, grade = ?6, department_id = ?7, is_active = ?8, updated_at = ?9
         WHERE id = ?10",
        params![
            nip,
            name,
            name_no_title,
            input.position.trim(),
            input.rank.trim(),
            input.grade.trim(),
            input.department_id,
            if input.is_active { 1 } else { 0 },
            now,
            id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("Pegawai tidak ditemukan".to_string()));
    }
    get_employee_by_id(conn, id)
}

pub fn toggle_employee_status(conn: &Connection, id: i64, is_active: bool) -> AppResult<Employee> {
    let now = now_iso();
    let changed = conn.execute(
        "UPDATE employees SET is_active = ?1, updated_at = ?2 WHERE id = ?3",
        params![if is_active { 1 } else { 0 }, now, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("Pegawai tidak ditemukan".to_string()));
    }
    get_employee_by_id(conn, id)
}

pub fn get_employee_trip_history(
    conn: &Connection,
    employee_id: i64,
) -> AppResult<Vec<EmployeeTripHistoryItem>> {
    let mut stmt = conn.prepare(
        "SELECT ot.id, ot.assignment_number, ot.assignment_date, ot.trip_type,
                ot.destination, ot.purpose, ot.departure_date, ot.return_date, ot.duration_days
         FROM trip_participants tp
         JOIN official_trips ot ON ot.id = tp.official_trip_id
         WHERE tp.employee_id = ?1
           AND ot.deleted_at IS NULL
         ORDER BY ot.departure_date DESC, ot.id DESC",
    )?;
    let rows = stmt.query_map(params![employee_id], |r| {
        Ok(EmployeeTripHistoryItem {
            trip_id: r.get(0)?,
            assignment_number: r.get(1)?,
            assignment_date: r.get(2)?,
            trip_type: r.get(3)?,
            destination: r.get(4)?,
            purpose: r.get(5)?,
            departure_date: r.get(6)?,
            return_date: r.get(7)?,
            duration_days: r.get(8)?,
        })
    })?;

    let mut items = Vec::new();
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}
