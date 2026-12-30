use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{AppError, AppResult};
use crate::models::department::{Department, DepartmentFilter, DepartmentInput};
use crate::utils::date::now_iso;

pub fn list_departments(conn: &Connection, filter: &DepartmentFilter) -> AppResult<Vec<Department>> {
    let search = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let active_only = filter.active_only.unwrap_or(false);

    let mut stmt = conn.prepare(
        "SELECT d.id, d.name, d.description, d.is_active,
                (SELECT COUNT(*) FROM employees e WHERE e.department_id = d.id) AS employee_count,
                d.created_at, d.updated_at
         FROM departments d
         WHERE (?1 IS NULL OR LOWER(d.name) LIKE ?1 OR LOWER(d.description) LIKE ?1)
           AND (?2 = 0 OR d.is_active = 1)
         ORDER BY d.is_active DESC, d.name ASC",
    )?;

    let rows = stmt.query_map(params![search, if active_only { 1 } else { 0 }], |r| {
        Ok(Department {
            id: r.get(0)?,
            name: r.get(1)?,
            description: r.get(2)?,
            is_active: r.get::<_, i64>(3)? != 0,
            employee_count: r.get(4)?,
            created_at: r.get(5)?,
            updated_at: r.get(6)?,
        })
    })?;

    let mut items = Vec::new();
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}

pub fn get_department_by_id(conn: &Connection, id: i64) -> AppResult<Department> {
    conn.query_row(
        "SELECT d.id, d.name, d.description, d.is_active,
                (SELECT COUNT(*) FROM employees e WHERE e.department_id = d.id) AS employee_count,
                d.created_at, d.updated_at
         FROM departments d
         WHERE d.id = ?1",
        params![id],
        |r| {
            Ok(Department {
                id: r.get(0)?,
                name: r.get(1)?,
                description: r.get(2)?,
                is_active: r.get::<_, i64>(3)? != 0,
                employee_count: r.get(4)?,
                created_at: r.get(5)?,
                updated_at: r.get(6)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound("Bidang tidak ditemukan".to_string()))
}

pub fn find_department_by_name_ci(conn: &Connection, name: &str) -> AppResult<Option<i64>> {
    conn.query_row(
        "SELECT id FROM departments WHERE LOWER(TRIM(name)) = LOWER(TRIM(?1))",
        params![name],
        |r| r.get(0),
    )
    .optional()
    .map_err(Into::into)
}

pub fn create_department(conn: &Connection, input: &DepartmentInput) -> AppResult<Department> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("Nama bidang wajib diisi".to_string()));
    }
    if find_department_by_name_ci(conn, name)?.is_some() {
        return Err(AppError::Conflict(format!(
            "Bidang '{}' sudah terdaftar",
            name
        )));
    }
    let now = now_iso();
    conn.execute(
        "INSERT INTO departments (name, description, is_active, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?4)",
        params![
            name,
            input.description.trim(),
            if input.is_active { 1 } else { 0 },
            now
        ],
    )?;
    let id = conn.last_insert_rowid();
    get_department_by_id(conn, id)
}

pub fn update_department(
    conn: &Connection,
    id: i64,
    input: &DepartmentInput,
) -> AppResult<Department> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("Nama bidang wajib diisi".to_string()));
    }
    if let Some(existing_id) = find_department_by_name_ci(conn, name)? {
        if existing_id != id {
            return Err(AppError::Conflict(format!(
                "Bidang '{}' sudah digunakan",
                name
            )));
        }
    }
    let now = now_iso();
    let changed = conn.execute(
        "UPDATE departments SET name = ?1, description = ?2, is_active = ?3, updated_at = ?4 WHERE id = ?5",
        params![
            name,
            input.description.trim(),
            if input.is_active { 1 } else { 0 },
            now,
            id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("Bidang tidak ditemukan".to_string()));
    }
    get_department_by_id(conn, id)
}

pub fn toggle_department_status(conn: &Connection, id: i64, is_active: bool) -> AppResult<Department> {
    let now = now_iso();
    let changed = conn.execute(
        "UPDATE departments SET is_active = ?1, updated_at = ?2 WHERE id = ?3",
        params![if is_active { 1 } else { 0 }, now, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("Bidang tidak ditemukan".to_string()));
    }
    get_department_by_id(conn, id)
}
