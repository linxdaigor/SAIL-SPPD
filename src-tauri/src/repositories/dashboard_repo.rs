use std::collections::HashMap;

use chrono::{Datelike, Local};
use rusqlite::{params, Connection};

use crate::error::AppResult;
use crate::models::dashboard::{
    DashboardSummary, DepartmentStat, EmployeeTripRecapStat, MonthlyTripStat, RecentTripItem,
    TopEmployeeStat, TripTypeBreakdown,
};

const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];

pub fn get_dashboard_summary(
    conn: &Connection,
    year: Option<i32>,
    employee_id: Option<i64>,
) -> AppResult<DashboardSummary> {
    let target_year = year.unwrap_or_else(|| Local::now().year());
    let year_str = format!("{:04}", target_year);

    let active_employees: i64 = conn.query_row(
        "SELECT COUNT(*) FROM employees WHERE is_active = 1",
        [],
        |r| r.get(0),
    )?;

    let total_trips: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT ot.id)
         FROM official_trips ot
         WHERE ot.deleted_at IS NULL
           AND (?1 IS NULL OR EXISTS (
                SELECT 1 FROM trip_participants tp
                WHERE tp.official_trip_id = ot.id AND tp.employee_id = ?1
           ))",
        params![employee_id],
        |r| r.get(0),
    )?;

    let total_participations: i64 = conn.query_row(
        "SELECT COUNT(*)
         FROM trip_participants tp
         JOIN official_trips ot ON ot.id = tp.official_trip_id
         WHERE ot.deleted_at IS NULL
           AND (?1 IS NULL OR tp.employee_id = ?1)",
        params![employee_id],
        |r| r.get(0),
    )?;

    let total_employee_days: i64 = conn.query_row(
        "SELECT COALESCE(SUM(ot.duration_days), 0)
         FROM trip_participants tp
         JOIN official_trips ot ON ot.id = tp.official_trip_id
         WHERE ot.deleted_at IS NULL
           AND (?1 IS NULL OR tp.employee_id = ?1)",
        params![employee_id],
        |r| r.get(0),
    )?;

    let current_year_trips: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT ot.id)
         FROM official_trips ot
         WHERE ot.deleted_at IS NULL
           AND strftime('%Y', ot.departure_date) = ?1
           AND (?2 IS NULL OR EXISTS (
                SELECT 1 FROM trip_participants tp
                WHERE tp.official_trip_id = ot.id AND tp.employee_id = ?2
           ))",
        params![year_str, employee_id],
        |r| r.get(0),
    )?;

    let (dalam_daerah, luar_daerah): (i64, i64) = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN ot.trip_type = 'dalam_daerah' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ot.trip_type = 'luar_daerah' THEN 1 ELSE 0 END), 0)
         FROM official_trips ot
         WHERE ot.deleted_at IS NULL
           AND strftime('%Y', ot.departure_date) = ?1
           AND (?2 IS NULL OR EXISTS (
                SELECT 1 FROM trip_participants tp
                WHERE tp.official_trip_id = ot.id AND tp.employee_id = ?2
           ))",
        params![year_str, employee_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;

    // Monthly trip counts
    let mut monthly_map: HashMap<u32, (i64, i64, i64, i64)> = HashMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT CAST(strftime('%m', ot.departure_date) AS INTEGER) AS m,
                    COUNT(DISTINCT ot.id) AS total,
                    COALESCE(SUM(CASE WHEN ot.trip_type = 'dalam_daerah' THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN ot.trip_type = 'luar_daerah' THEN 1 ELSE 0 END), 0)
             FROM official_trips ot
             WHERE ot.deleted_at IS NULL
               AND strftime('%Y', ot.departure_date) = ?1
               AND (?2 IS NULL OR EXISTS (
                    SELECT 1 FROM trip_participants tp
                    WHERE tp.official_trip_id = ot.id AND tp.employee_id = ?2
               ))
             GROUP BY m",
        )?;
        let rows = stmt.query_map(params![year_str, employee_id], |r| {
            Ok((
                r.get::<_, u32>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })?;
        for r in rows {
            let (m, tot, dd, ld) = r?;
            monthly_map.insert(m, (tot, dd, ld, 0));
        }
    }

    // Monthly participation counts
    {
        let mut stmt = conn.prepare(
            "SELECT CAST(strftime('%m', ot.departure_date) AS INTEGER) AS m,
                    COUNT(*) AS parts
             FROM trip_participants tp
             JOIN official_trips ot ON ot.id = tp.official_trip_id
             WHERE ot.deleted_at IS NULL
               AND strftime('%Y', ot.departure_date) = ?1
               AND (?2 IS NULL OR tp.employee_id = ?2)
             GROUP BY m",
        )?;
        let rows = stmt.query_map(params![year_str, employee_id], |r| {
            Ok((r.get::<_, u32>(0)?, r.get::<_, i64>(1)?))
        })?;
        for r in rows {
            let (m, parts) = r?;
            let entry = monthly_map.entry(m).or_insert((0, 0, 0, 0));
            entry.3 = parts;
        }
    }

    let mut monthly_stats = Vec::with_capacity(12);
    for m in 1..=12u32 {
        let (total_trips, dd, ld, parts) = monthly_map.get(&m).copied().unwrap_or((0, 0, 0, 0));
        monthly_stats.push(MonthlyTripStat {
            month: m,
            label: MONTH_NAMES[(m - 1) as usize].to_string(),
            total_trips,
            dalam_daerah: dd,
            luar_daerah: ld,
            total_participations: parts,
        });
    }

    // Top 10 employees with Dalam Daerah & Luar Daerah breakdown
    let mut top_employees = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT e.id, e.nip, e.name, e.position, d.name,
                    COUNT(ot.id) AS trip_count,
                    COALESCE(SUM(CASE WHEN ot.trip_type = 'dalam_daerah' THEN 1 ELSE 0 END), 0) AS dd_count,
                    COALESCE(SUM(CASE WHEN ot.trip_type = 'luar_daerah' THEN 1 ELSE 0 END), 0) AS ld_count,
                    COALESCE(SUM(ot.duration_days), 0) AS total_days
             FROM employees e
             LEFT JOIN departments d ON d.id = e.department_id
             JOIN trip_participants tp ON tp.employee_id = e.id
             JOIN official_trips ot ON ot.id = tp.official_trip_id
                AND ot.deleted_at IS NULL
                AND strftime('%Y', ot.departure_date) = ?1
             WHERE (?2 IS NULL OR e.id = ?2)
             GROUP BY e.id
             ORDER BY trip_count DESC, ld_count DESC, e.name ASC
             LIMIT 10",
        )?;
        let rows = stmt.query_map(params![year_str, employee_id], |r| {
            Ok(TopEmployeeStat {
                employee_id: r.get(0)?,
                nip: r.get(1)?,
                name: r.get(2)?,
                position: r.get(3)?,
                department_name: r.get(4)?,
                trip_count: r.get(5)?,
                dalam_daerah_count: r.get(6)?,
                luar_daerah_count: r.get(7)?,
                total_days: r.get(8)?,
            })
        })?;
        for r in rows {
            top_employees.push(r?);
        }
    }

    // Per-employee trip recap for selected year (and optional employee filter)
    let mut employee_recap = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT e.id, e.nip, e.name, e.position, d.name, e.is_active,
                    COALESCE(SUM(CASE WHEN ot.trip_type = 'dalam_daerah' THEN 1 ELSE 0 END), 0) AS dd_count,
                    COALESCE(SUM(CASE WHEN ot.trip_type = 'luar_daerah' THEN 1 ELSE 0 END), 0) AS ld_count,
                    COUNT(ot.id) AS total_trips
             FROM employees e
             LEFT JOIN departments d ON d.id = e.department_id
             LEFT JOIN trip_participants tp ON tp.employee_id = e.id
             LEFT JOIN official_trips ot ON ot.id = tp.official_trip_id
                AND ot.deleted_at IS NULL
                AND strftime('%Y', ot.departure_date) = ?1
             WHERE (?2 IS NULL OR e.id = ?2)
             GROUP BY e.id
             ORDER BY total_trips DESC, e.is_active DESC, e.name ASC",
        )?;
        let rows = stmt.query_map(params![year_str, employee_id], |r| {
            Ok(EmployeeTripRecapStat {
                employee_id: r.get(0)?,
                nip: r.get(1)?,
                name: r.get(2)?,
                position: r.get(3)?,
                department_name: r.get(4)?,
                is_active: r.get::<_, i64>(5)? != 0,
                dalam_daerah_count: r.get(6)?,
                luar_daerah_count: r.get(7)?,
                total_trips: r.get(8)?,
            })
        })?;
        for r in rows {
            employee_recap.push(r?);
        }
    }

    // Department statistics
    let mut department_stats = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT d.id, d.name,
                    (SELECT COUNT(*) FROM employees e2 WHERE e2.department_id = d.id AND e2.is_active = 1) AS active_emp,
                    COUNT(ot.id) AS participations,
                    COALESCE(SUM(CASE WHEN ot.trip_type = 'dalam_daerah' THEN 1 ELSE 0 END), 0) AS dd_count,
                    COALESCE(SUM(CASE WHEN ot.trip_type = 'luar_daerah' THEN 1 ELSE 0 END), 0) AS ld_count,
                    COALESCE(SUM(ot.duration_days), 0) AS total_days
             FROM departments d
             LEFT JOIN employees e ON e.department_id = d.id
             LEFT JOIN trip_participants tp ON tp.employee_id = e.id
             LEFT JOIN official_trips ot ON ot.id = tp.official_trip_id
                AND ot.deleted_at IS NULL
                AND strftime('%Y', ot.departure_date) = ?1
             GROUP BY d.id
             ORDER BY participations DESC, d.name ASC",
        )?;
        let rows = stmt.query_map(params![year_str], |r| {
            Ok(DepartmentStat {
                department_id: Some(r.get(0)?),
                department_name: r.get(1)?,
                active_employees: r.get(2)?,
                participations: r.get(3)?,
                dalam_daerah_count: r.get(4)?,
                luar_daerah_count: r.get(5)?,
                total_days: r.get(6)?,
            })
        })?;
        for r in rows {
            department_stats.push(r?);
        }
    }

    // Recent trips (latest 8 active trips, optionally filtered by employee)
    let mut recent_trips = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT ot.id, ot.assignment_number, ot.assignment_date, ot.trip_type,
                    ot.destination, ot.departure_date, ot.return_date, ot.duration_days,
                    (SELECT COUNT(*) FROM trip_participants tp WHERE tp.official_trip_id = ot.id) AS p_count
             FROM official_trips ot
             WHERE ot.deleted_at IS NULL
               AND (?1 IS NULL OR EXISTS (
                    SELECT 1 FROM trip_participants tp2
                    WHERE tp2.official_trip_id = ot.id AND tp2.employee_id = ?1
               ))
             ORDER BY ot.departure_date DESC, ot.id DESC
             LIMIT 8",
        )?;
        let rows = stmt.query_map(params![employee_id], |r| {
            Ok(RecentTripItem {
                id: r.get(0)?,
                assignment_number: r.get(1)?,
                assignment_date: r.get(2)?,
                trip_type: r.get(3)?,
                destination: r.get(4)?,
                departure_date: r.get(5)?,
                return_date: r.get(6)?,
                duration_days: r.get(7)?,
                participant_count: r.get(8)?,
            })
        })?;
        for r in rows {
            recent_trips.push(r?);
        }
    }

    Ok(DashboardSummary {
        year: target_year,
        employee_id,
        active_employees,
        total_trips,
        total_participations,
        total_employee_days,
        current_year_trips,
        type_breakdown: TripTypeBreakdown {
            dalam_daerah,
            luar_daerah,
        },
        monthly_stats,
        top_employees,
        employee_recap,
        department_stats,
        recent_trips,
    })
}
