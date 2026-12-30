use std::collections::HashMap;

use regex::Regex;
use rusqlite::{params, Connection};

use crate::error::AppResult;
use crate::models::auth::OpdSettings;
use crate::models::report::{
    BpkLampiran8aRow, BpkLampiran8bRow, BpkLampiranReportData, ReportFilter, ReportTableData,
};
use crate::models::trip::TripFilter;
use crate::repositories::trip_repo::list_trips;
use crate::utils::date::format_dd_mm_yyyy;

fn trip_type_label(code: &str) -> &'static str {
    match code {
        "dalam_daerah" => "Dalam Daerah",
        "luar_daerah" => "Luar Daerah",
        _ => "-",
    }
}

fn build_period_label(filter: &ReportFilter) -> String {
    if let (Some(s), Some(e)) = (
        filter.start_date.as_deref().filter(|v| !v.trim().is_empty()),
        filter.end_date.as_deref().filter(|v| !v.trim().is_empty()),
    ) {
        return format!(
            "{} s.d. {}",
            format_dd_mm_yyyy(s),
            format_dd_mm_yyyy(e)
        );
    }
    if let Some(y) = filter.year {
        return format!("Tahun {}", y);
    }
    "Semua Periode".to_string()
}

fn format_indonesian_month_year(ym: &str) -> String {
    let parts: Vec<&str> = ym.trim().split('-').collect();
    if parts.len() == 2 {
        let month_name = match parts[1] {
            "01" => "Januari",
            "02" => "Februari",
            "03" => "Maret",
            "04" => "April",
            "05" => "Mei",
            "06" => "Juni",
            "07" => "Juli",
            "08" => "Agustus",
            "09" => "September",
            "10" => "Oktober",
            "11" => "November",
            "12" => "Desember",
            _ => parts[1],
        };
        format!("{} {}", month_name, parts[0])
    } else {
        ym.to_string()
    }
}

fn to_title_case_destination(cleaned: &str) -> String {
    let re_word = Regex::new(r"(?i)\b([a-zA-Z])([a-zA-Z]*)").expect("valid word regex");
    re_word
        .replace_all(&cleaned.to_lowercase(), |caps: &regex::Captures| {
            let first = caps[1].to_uppercase();
            let rest = &caps[2];
            format!("{}{}", first, rest)
        })
        .to_string()
}

/// Normalize destination text using REGEX so variations like "Jakarta", "JAKARTA",
/// and "  jakarta  " are counted together as the same destination.
pub fn normalize_destination_key(raw: &str) -> (String, String) {
    let re_edge_punct = Regex::new(r"^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$").expect("valid regex");
    let re_spaces = Regex::new(r"\s+").expect("valid regex");
    let re_case_prefix = Regex::new(r"(?i)^(kota|kab\.?|kabupaten)\s+").expect("valid regex");

    let collapsed = re_spaces.replace_all(raw.trim(), " ");
    let trimmed = re_edge_punct.replace_all(&collapsed, "");
    let key = trimmed.to_lowercase();
    let _ = re_case_prefix; // preserves exact wording while folding case & whitespace
    let display = if trimmed.is_empty() {
        "-".to_string()
    } else if trimmed == trimmed.to_uppercase() || trimmed == trimmed.to_lowercase() {
        to_title_case_destination(&trimmed)
    } else {
        trimmed.to_string()
    };
    (key, display)
}

pub fn build_report_data(conn: &Connection, filter: &ReportFilter) -> AppResult<ReportTableData> {
    let report_type = filter
        .report_type
        .as_deref()
        .unwrap_or("all_trips")
        .trim();
    let period_label = build_period_label(filter);

    let year_str = filter.year.map(|y| format!("{:04}", y));
    let start_date = filter
        .start_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let end_date = filter
        .end_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let trip_type_filter = match report_type {
        "dalam_daerah" => Some("dalam_daerah".to_string()),
        "luar_daerah" => Some("luar_daerah".to_string()),
        _ => filter
            .trip_type
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "all")
            .map(|s| s.to_string()),
    };

    match report_type {
        "all_trips" | "dalam_daerah" | "luar_daerah" => {
            let title = match report_type {
                "dalam_daerah" => "Laporan Perjalanan Dinas Dalam Daerah",
                "luar_daerah" => "Laporan Perjalanan Dinas Luar Daerah",
                _ => "Laporan Seluruh Surat Tugas Perjalanan Dinas",
            };
            let trips = list_trips(
                conn,
                &TripFilter {
                    search: None,
                    trip_type: trip_type_filter,
                    department_id: filter.department_id,
                    employee_id: filter.employee_id,
                    year: filter.year,
                    start_date,
                    end_date,
                    include_deleted: Some(false),
                },
            )?;
            let columns = vec![
                "No".to_string(),
                "No. Surat Tugas".to_string(),
                "Tgl Surat".to_string(),
                "Jenis".to_string(),
                "Tujuan".to_string(),
                "Keperluan".to_string(),
                "Berangkat".to_string(),
                "Kembali".to_string(),
                "Hari".to_string(),
                "Peserta".to_string(),
            ];
            let mut dalam_daerah_total = 0i64;
            let mut luar_daerah_total = 0i64;
            for t in &trips {
                if t.trip_type == "dalam_daerah" {
                    dalam_daerah_total += 1;
                } else if t.trip_type == "luar_daerah" {
                    luar_daerah_total += 1;
                }
            }
            let total_trips_summary = trips.len() as i64;
            let rows: Vec<Vec<String>> = trips
                .into_iter()
                .enumerate()
                .map(|(i, t)| {
                    vec![
                        (i + 1).to_string(),
                        t.assignment_number,
                        format_dd_mm_yyyy(&t.assignment_date),
                        trip_type_label(&t.trip_type).to_string(),
                        t.destination,
                        t.purpose,
                        format_dd_mm_yyyy(&t.departure_date),
                        format_dd_mm_yyyy(&t.return_date),
                        t.duration_days.to_string(),
                        t.participant_names.join(", "),
                    ]
                })
                .collect();
            let total_rows = rows.len();
            Ok(ReportTableData {
                title: title.to_string(),
                period_label,
                columns,
                rows,
                total_rows,
                dalam_daerah_total,
                luar_daerah_total,
                total_trips_summary,
            })
        }
        "destination_recap" => {
            let mut stmt = conn.prepare(
                "SELECT ot.destination,
                        ot.trip_type,
                        ot.duration_days,
                        (SELECT COUNT(*) FROM trip_participants tp WHERE tp.official_trip_id = ot.id) AS p_count
                 FROM official_trips ot
                 WHERE ot.deleted_at IS NULL
                   AND (?1 IS NULL OR ot.trip_type = ?1)
                   AND (?2 IS NULL OR strftime('%Y', ot.departure_date) = ?2)
                   AND (?3 IS NULL OR ot.departure_date >= ?3)
                   AND (?4 IS NULL OR ot.departure_date <= ?4)
                   AND (?5 IS NULL OR EXISTS (
                        SELECT 1 FROM trip_participants tp2
                        JOIN employees e2 ON e2.id = tp2.employee_id
                        WHERE tp2.official_trip_id = ot.id AND e2.department_id = ?5
                   ))
                   AND (?6 IS NULL OR EXISTS (
                        SELECT 1 FROM trip_participants tp3
                        WHERE tp3.official_trip_id = ot.id AND tp3.employee_id = ?6
                   ))",
            )?;

            struct DestAcc {
                display: String,
                visit_count: i64,
                dd_count: i64,
                ld_count: i64,
                participant_count: i64,
                total_days: i64,
            }

            let mut groups: HashMap<String, DestAcc> = HashMap::new();
            let mut dalam_daerah_total = 0i64;
            let mut luar_daerah_total = 0i64;
            let mut total_trips_summary = 0i64;

            let mapped = stmt.query_map(
                params![
                    trip_type_filter,
                    year_str,
                    start_date,
                    end_date,
                    filter.department_id,
                    filter.employee_id
                ],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                    ))
                },
            )?;

            for item in mapped {
                let (dest_raw, ttype, days, p_count) = item?;
                let (key, display) = normalize_destination_key(&dest_raw);
                let dd = if ttype == "dalam_daerah" { 1 } else { 0 };
                let ld = if ttype == "luar_daerah" { 1 } else { 0 };
                dalam_daerah_total += dd;
                luar_daerah_total += ld;
                total_trips_summary += 1;

                let entry = groups.entry(key).or_insert(DestAcc {
                    display: display.clone(),
                    visit_count: 0,
                    dd_count: 0,
                    ld_count: 0,
                    participant_count: 0,
                    total_days: 0,
                });
                if entry.display == to_title_case_destination(&entry.display)
                    && display != display.to_uppercase()
                    && display != display.to_lowercase()
                {
                    entry.display = display;
                }
                entry.visit_count += 1;
                entry.dd_count += dd;
                entry.ld_count += ld;
                entry.participant_count += p_count;
                entry.total_days += days;
            }

            let mut list: Vec<DestAcc> = groups.into_values().collect();
            list.sort_by(|a, b| {
                b.visit_count
                    .cmp(&a.visit_count)
                    .then_with(|| a.display.to_lowercase().cmp(&b.display.to_lowercase()))
            });

            let rows: Vec<Vec<String>> = list
                .into_iter()
                .enumerate()
                .map(|(i, acc)| {
                    vec![
                        (i + 1).to_string(),
                        acc.display,
                        acc.visit_count.to_string(),
                        acc.dd_count.to_string(),
                        acc.ld_count.to_string(),
                        acc.participant_count.to_string(),
                        acc.total_days.to_string(),
                    ]
                })
                .collect();
            let total_rows = rows.len();

            Ok(ReportTableData {
                title: "Rekap Tujuan Perjalanan Dinas".to_string(),
                period_label,
                columns: vec![
                    "No".to_string(),
                    "Tujuan Perjalanan".to_string(),
                    "Jumlah Kunjungan".to_string(),
                    "Dalam Daerah".to_string(),
                    "Luar Daerah".to_string(),
                    "Total Peserta".to_string(),
                    "Total Hari".to_string(),
                ],
                rows,
                total_rows,
                dalam_daerah_total,
                luar_daerah_total,
                total_trips_summary,
            })
        }
        "destination_employee_detail" => {
            let mut stmt = conn.prepare(
                "SELECT strftime('%Y-%m', ot.departure_date) AS ym,
                        ot.destination,
                        e.id,
                        e.name,
                        COALESCE(e.nip, '-'),
                        ot.trip_type,
                        ot.duration_days,
                        ot.assignment_number
                 FROM trip_participants tp
                 JOIN official_trips ot ON ot.id = tp.official_trip_id
                 JOIN employees e ON e.id = tp.employee_id
                 WHERE ot.deleted_at IS NULL
                   AND (?1 IS NULL OR ot.trip_type = ?1)
                   AND (?2 IS NULL OR strftime('%Y', ot.departure_date) = ?2)
                   AND (?3 IS NULL OR ot.departure_date >= ?3)
                   AND (?4 IS NULL OR ot.departure_date <= ?4)
                   AND (?5 IS NULL OR e.department_id = ?5)
                   AND (?6 IS NULL OR e.id = ?6)
                 ORDER BY ym ASC, ot.departure_date ASC, e.name ASC",
            )?;

            struct DestEmpMonthAcc {
                ym: String,
                ym_label: String,
                dest_display: String,
                employee_name: String,
                nip: String,
                visit_count: i64,
                dd_count: i64,
                ld_count: i64,
                total_days: i64,
                assignment_numbers: Vec<String>,
            }

            let mut groups: HashMap<(String, String, i64), DestEmpMonthAcc> = HashMap::new();
            let mut dalam_daerah_total = 0i64;
            let mut luar_daerah_total = 0i64;
            let mut total_trips_summary = 0i64;

            let mapped = stmt.query_map(
                params![
                    trip_type_filter,
                    year_str,
                    start_date,
                    end_date,
                    filter.department_id,
                    filter.employee_id
                ],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, i64>(6)?,
                        r.get::<_, String>(7)?,
                    ))
                },
            )?;

            for item in mapped {
                let (ym, dest_raw, emp_id, emp_name, nip, ttype, days, assign_no) = item?;
                let (dest_key, dest_display) = normalize_destination_key(&dest_raw);
                let dd = if ttype == "dalam_daerah" { 1 } else { 0 };
                let ld = if ttype == "luar_daerah" { 1 } else { 0 };
                dalam_daerah_total += dd;
                luar_daerah_total += ld;
                total_trips_summary += 1;

                let entry = groups
                    .entry((ym.clone(), dest_key, emp_id))
                    .or_insert_with(|| DestEmpMonthAcc {
                        ym_label: format_indonesian_month_year(&ym),
                        ym,
                        dest_display: dest_display.clone(),
                        employee_name: emp_name,
                        nip,
                        visit_count: 0,
                        dd_count: 0,
                        ld_count: 0,
                        total_days: 0,
                        assignment_numbers: Vec::new(),
                    });
                // Prefer mixed-case destination spelling if encountered
                if entry.dest_display == to_title_case_destination(&entry.dest_display)
                    && dest_display != dest_display.to_uppercase()
                    && dest_display != dest_display.to_lowercase()
                {
                    entry.dest_display = dest_display;
                }
                entry.visit_count += 1;
                entry.dd_count += dd;
                entry.ld_count += ld;
                entry.total_days += days;
                if !entry.assignment_numbers.contains(&assign_no) {
                    entry.assignment_numbers.push(assign_no);
                }
            }

            let mut list: Vec<DestEmpMonthAcc> = groups.into_values().collect();
            list.sort_by(|a, b| {
                a.ym.cmp(&b.ym)
                    .then_with(|| b.visit_count.cmp(&a.visit_count))
                    .then_with(|| {
                        a.dest_display
                            .to_lowercase()
                            .cmp(&b.dest_display.to_lowercase())
                    })
                    .then_with(|| {
                        a.employee_name
                            .to_lowercase()
                            .cmp(&b.employee_name.to_lowercase())
                    })
            });

            let rows: Vec<Vec<String>> = list
                .into_iter()
                .enumerate()
                .map(|(i, acc)| {
                    vec![
                        (i + 1).to_string(),
                        acc.ym_label,
                        acc.dest_display,
                        acc.employee_name,
                        acc.nip,
                        acc.dd_count.to_string(),
                        acc.ld_count.to_string(),
                        acc.visit_count.to_string(),
                        acc.total_days.to_string(),
                        acc.assignment_numbers.join(", "),
                    ]
                })
                .collect();
            let total_rows = rows.len();

            Ok(ReportTableData {
                title: "Rekap Tujuan Perjalanan Dinas per Bulan & Pegawai".to_string(),
                period_label,
                columns: vec![
                    "No".to_string(),
                    "Periode Bulan".to_string(),
                    "Tujuan Perjalanan".to_string(),
                    "Nama Pegawai".to_string(),
                    "NIP".to_string(),
                    "Dalam Daerah".to_string(),
                    "Luar Daerah".to_string(),
                    "Jumlah Kunjungan".to_string(),
                    "Total Hari".to_string(),
                    "No. Surat Tugas".to_string(),
                ],
                rows,
                total_rows,
                dalam_daerah_total,
                luar_daerah_total,
                total_trips_summary,
            })
        }
        "employee_history" => {
            let mut stmt = conn.prepare(
                "SELECT ot.assignment_number, e.name, COALESCE(e.nip, '-'), COALESCE(d.name, '-'),
                        ot.destination, ot.purpose, ot.trip_type
                 FROM trip_participants tp
                 JOIN official_trips ot ON ot.id = tp.official_trip_id
                 JOIN employees e ON e.id = tp.employee_id
                 LEFT JOIN departments d ON d.id = e.department_id
                 WHERE ot.deleted_at IS NULL
                   AND (?1 IS NULL OR e.id = ?1)
                   AND (?2 IS NULL OR e.department_id = ?2)
                   AND (?3 IS NULL OR ot.trip_type = ?3)
                   AND (?4 IS NULL OR strftime('%Y', ot.departure_date) = ?4)
                   AND (?5 IS NULL OR ot.departure_date >= ?5)
                   AND (?6 IS NULL OR ot.departure_date <= ?6)
                 ORDER BY e.name ASC, ot.departure_date DESC, ot.id DESC",
            )?;
            let mapped = stmt.query_map(
                params![
                    filter.employee_id,
                    filter.department_id,
                    trip_type_filter,
                    year_str,
                    start_date,
                    end_date
                ],
                |r| {
                    let ttype = r.get::<_, String>(6)?;
                    let dd: i64 = if ttype == "dalam_daerah" { 1 } else { 0 };
                    let ld: i64 = if ttype == "luar_daerah" { 1 } else { 0 };
                    let total_perjalanan = dd + ld;
                    Ok((
                        dd,
                        ld,
                        vec![
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, String>(2)?,
                            r.get::<_, String>(3)?,
                            r.get::<_, String>(4)?,
                            r.get::<_, String>(5)?,
                            dd.to_string(),
                            ld.to_string(),
                            total_perjalanan.to_string(),
                        ],
                    ))
                },
            )?;
            let mut rows = Vec::new();
            let mut dalam_daerah_total = 0i64;
            let mut luar_daerah_total = 0i64;
            for (idx, item) in mapped.enumerate() {
                let (dd, ld, vals) = item?;
                dalam_daerah_total += dd;
                luar_daerah_total += ld;
                let mut row = vec![(idx + 1).to_string()];
                row.extend(vals);
                rows.push(row);
            }
            let total_rows = rows.len();
            Ok(ReportTableData {
                title: "Laporan Riwayat Perjalanan per Pegawai".to_string(),
                period_label,
                columns: vec![
                    "No".to_string(),
                    "No. Surat Tugas".to_string(),
                    "Nama".to_string(),
                    "NIP".to_string(),
                    "Bidang".to_string(),
                    "Tujuan".to_string(),
                    "Keperluan".to_string(),
                    "Dalam Daerah".to_string(),
                    "Luar Daerah".to_string(),
                    "Total Perjalanan".to_string(),
                ],
                rows,
                total_rows,
                dalam_daerah_total,
                luar_daerah_total,
                total_trips_summary: total_rows as i64,
            })
        }
        "department_recap" => {
            let mut stmt = conn.prepare(
                "SELECT d.name,
                        COUNT(DISTINCT CASE WHEN ot.id IS NOT NULL THEN ot.id END) AS unique_trips,
                        COUNT(ot.id) AS participations,
                        COALESCE(SUM(CASE WHEN ot.trip_type = 'dalam_daerah' THEN 1 ELSE 0 END), 0) AS dd_parts,
                        COALESCE(SUM(CASE WHEN ot.trip_type = 'luar_daerah' THEN 1 ELSE 0 END), 0) AS ld_parts,
                        COALESCE(SUM(ot.duration_days), 0) AS total_days
                 FROM departments d
                 LEFT JOIN employees e ON e.department_id = d.id
                 LEFT JOIN trip_participants tp ON tp.employee_id = e.id
                 LEFT JOIN official_trips ot ON ot.id = tp.official_trip_id
                    AND ot.deleted_at IS NULL
                    AND (?1 IS NULL OR ot.trip_type = ?1)
                    AND (?2 IS NULL OR strftime('%Y', ot.departure_date) = ?2)
                    AND (?3 IS NULL OR ot.departure_date >= ?3)
                    AND (?4 IS NULL OR ot.departure_date <= ?4)
                 WHERE (?5 IS NULL OR d.id = ?5)
                 GROUP BY d.id
                 ORDER BY participations DESC, d.name ASC",
            )?;
            let mapped = stmt.query_map(
                params![
                    trip_type_filter,
                    year_str,
                    start_date,
                    end_date,
                    filter.department_id
                ],
                |r| {
                    Ok((
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, i64>(4)?,
                        vec![
                            r.get::<_, String>(0)?,
                            r.get::<_, i64>(1)?.to_string(),
                            r.get::<_, i64>(2)?.to_string(),
                            r.get::<_, i64>(3)?.to_string(),
                            r.get::<_, i64>(4)?.to_string(),
                            r.get::<_, i64>(5)?.to_string(),
                        ],
                    ))
                },
            )?;
            let mut rows = Vec::new();
            let mut total_trips_summary = 0i64;
            let mut dalam_daerah_total = 0i64;
            let mut luar_daerah_total = 0i64;
            for (idx, item) in mapped.enumerate() {
                let (tot, dd, ld, vals) = item?;
                total_trips_summary += tot;
                dalam_daerah_total += dd;
                luar_daerah_total += ld;
                let mut row = vec![(idx + 1).to_string()];
                row.extend(vals);
                rows.push(row);
            }
            let total_rows = rows.len();
            Ok(ReportTableData {
                title: "Rekapitulasi Perjalanan Dinas per Bidang".to_string(),
                period_label,
                columns: vec![
                    "No".to_string(),
                    "Nama Bidang".to_string(),
                    "Surat Tugas Unik".to_string(),
                    "Total Partisipasi".to_string(),
                    "Dalam Daerah".to_string(),
                    "Luar Daerah".to_string(),
                    "Total Hari Pegawai".to_string(),
                ],
                rows,
                total_rows,
                dalam_daerah_total,
                luar_daerah_total,
                total_trips_summary,
            })
        }
        "monthly_recap" => {
            let mut stmt = conn.prepare(
                "SELECT strftime('%Y-%m', ot.departure_date) AS ym,
                        COUNT(DISTINCT ot.id) AS total_trips,
                        COUNT(DISTINCT CASE WHEN ot.trip_type = 'dalam_daerah' THEN ot.id END) AS dd_trips,
                        COUNT(DISTINCT CASE WHEN ot.trip_type = 'luar_daerah' THEN ot.id END) AS ld_trips,
                        COUNT(tp.id) AS participations,
                        COALESCE(SUM(ot.duration_days), 0) AS total_days
                 FROM official_trips ot
                 LEFT JOIN trip_participants tp ON tp.official_trip_id = ot.id
                 LEFT JOIN employees e ON e.id = tp.employee_id
                 WHERE ot.deleted_at IS NULL
                   AND (?1 IS NULL OR ot.trip_type = ?1)
                   AND (?2 IS NULL OR strftime('%Y', ot.departure_date) = ?2)
                   AND (?3 IS NULL OR ot.departure_date >= ?3)
                   AND (?4 IS NULL OR ot.departure_date <= ?4)
                   AND (?5 IS NULL OR e.department_id = ?5)
                   AND (?6 IS NULL OR e.id = ?6)
                 GROUP BY ym
                 ORDER BY ym ASC",
            )?;
            let mapped = stmt.query_map(
                params![
                    trip_type_filter,
                    year_str,
                    start_date,
                    end_date,
                    filter.department_id,
                    filter.employee_id
                ],
                |r| {
                    Ok((
                        r.get::<_, i64>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                        vec![
                            r.get::<_, String>(0)?,
                            r.get::<_, i64>(1)?.to_string(),
                            r.get::<_, i64>(2)?.to_string(),
                            r.get::<_, i64>(3)?.to_string(),
                            r.get::<_, i64>(4)?.to_string(),
                            r.get::<_, i64>(5)?.to_string(),
                        ],
                    ))
                },
            )?;
            let mut rows = Vec::new();
            let mut total_trips_summary = 0i64;
            let mut dalam_daerah_total = 0i64;
            let mut luar_daerah_total = 0i64;
            for (idx, item) in mapped.enumerate() {
                let (tot, dd, ld, vals) = item?;
                total_trips_summary += tot;
                dalam_daerah_total += dd;
                luar_daerah_total += ld;
                let mut row = vec![(idx + 1).to_string()];
                row.extend(vals);
                rows.push(row);
            }
            let total_rows = rows.len();
            Ok(ReportTableData {
                title: "Rekapitulasi Perjalanan Dinas Bulanan".to_string(),
                period_label,
                columns: vec![
                    "No".to_string(),
                    "Bulan (YYYY-MM)".to_string(),
                    "Jumlah Surat Tugas".to_string(),
                    "Dalam Daerah".to_string(),
                    "Luar Daerah".to_string(),
                    "Partisipasi Pegawai".to_string(),
                    "Total Hari Pegawai".to_string(),
                ],
                rows,
                total_rows,
                dalam_daerah_total,
                luar_daerah_total,
                total_trips_summary,
            })
        }
        "yearly_recap" => {
            let mut stmt = conn.prepare(
                "SELECT strftime('%Y', ot.departure_date) AS yr,
                        COUNT(DISTINCT ot.id) AS total_trips,
                        COUNT(DISTINCT CASE WHEN ot.trip_type = 'dalam_daerah' THEN ot.id END) AS dd_trips,
                        COUNT(DISTINCT CASE WHEN ot.trip_type = 'luar_daerah' THEN ot.id END) AS ld_trips,
                        COUNT(tp.id) AS participations,
                        COALESCE(SUM(ot.duration_days), 0) AS total_days
                 FROM official_trips ot
                 LEFT JOIN trip_participants tp ON tp.official_trip_id = ot.id
                 LEFT JOIN employees e ON e.id = tp.employee_id
                 WHERE ot.deleted_at IS NULL
                   AND (?1 IS NULL OR ot.trip_type = ?1)
                   AND (?2 IS NULL OR strftime('%Y', ot.departure_date) = ?2)
                   AND (?3 IS NULL OR ot.departure_date >= ?3)
                   AND (?4 IS NULL OR ot.departure_date <= ?4)
                   AND (?5 IS NULL OR e.department_id = ?5)
                   AND (?6 IS NULL OR e.id = ?6)
                 GROUP BY yr
                 ORDER BY yr DESC",
            )?;
            let mapped = stmt.query_map(
                params![
                    trip_type_filter,
                    year_str,
                    start_date,
                    end_date,
                    filter.department_id,
                    filter.employee_id
                ],
                |r| {
                    Ok((
                        r.get::<_, i64>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                        vec![
                            r.get::<_, String>(0)?,
                            r.get::<_, i64>(1)?.to_string(),
                            r.get::<_, i64>(2)?.to_string(),
                            r.get::<_, i64>(3)?.to_string(),
                            r.get::<_, i64>(4)?.to_string(),
                            r.get::<_, i64>(5)?.to_string(),
                        ],
                    ))
                },
            )?;
            let mut rows = Vec::new();
            let mut total_trips_summary = 0i64;
            let mut dalam_daerah_total = 0i64;
            let mut luar_daerah_total = 0i64;
            for (idx, item) in mapped.enumerate() {
                let (tot, dd, ld, vals) = item?;
                total_trips_summary += tot;
                dalam_daerah_total += dd;
                luar_daerah_total += ld;
                let mut row = vec![(idx + 1).to_string()];
                row.extend(vals);
                rows.push(row);
            }
            let total_rows = rows.len();
            Ok(ReportTableData {
                title: "Rekapitulasi Perjalanan Dinas Tahunan".to_string(),
                period_label,
                columns: vec![
                    "No".to_string(),
                    "Tahun".to_string(),
                    "Jumlah Surat Tugas".to_string(),
                    "Dalam Daerah".to_string(),
                    "Luar Daerah".to_string(),
                    "Partisipasi Pegawai".to_string(),
                    "Total Hari Pegawai".to_string(),
                ],
                rows,
                total_rows,
                dalam_daerah_total,
                luar_daerah_total,
                total_trips_summary,
            })
        }
        "employee_trip_count" | "employee_total_days" => {
            let order_clause = if report_type == "employee_total_days" {
                "ORDER BY total_days DESC, trip_count DESC, e.name ASC"
            } else {
                "ORDER BY trip_count DESC, ld_count DESC, e.name ASC"
            };
            let sql = format!(
                "SELECT e.name, COALESCE(e.nip, '-'), e.position, COALESCE(d.name, '-'),
                        CASE WHEN e.is_active = 1 THEN 'Aktif' ELSE 'Nonaktif' END,
                        COALESCE(SUM(CASE WHEN ot.trip_type = 'dalam_daerah' THEN 1 ELSE 0 END), 0) AS dd_count,
                        COALESCE(SUM(CASE WHEN ot.trip_type = 'luar_daerah' THEN 1 ELSE 0 END), 0) AS ld_count,
                        COUNT(ot.id) AS trip_count,
                        COALESCE(SUM(ot.duration_days), 0) AS total_days
                 FROM employees e
                 LEFT JOIN departments d ON d.id = e.department_id
                 LEFT JOIN trip_participants tp ON tp.employee_id = e.id
                 LEFT JOIN official_trips ot ON ot.id = tp.official_trip_id
                    AND ot.deleted_at IS NULL
                    AND (?1 IS NULL OR ot.trip_type = ?1)
                    AND (?2 IS NULL OR strftime('%Y', ot.departure_date) = ?2)
                    AND (?3 IS NULL OR ot.departure_date >= ?3)
                    AND (?4 IS NULL OR ot.departure_date <= ?4)
                 WHERE (?5 IS NULL OR e.department_id = ?5)
                   AND (?6 IS NULL OR e.id = ?6)
                 GROUP BY e.id
                 {}",
                order_clause
            );
            let mut stmt = conn.prepare(&sql)?;
            let mapped = stmt.query_map(
                params![
                    trip_type_filter,
                    year_str,
                    start_date,
                    end_date,
                    filter.department_id,
                    filter.employee_id
                ],
                |r| {
                    Ok((
                        r.get::<_, i64>(5)?,
                        r.get::<_, i64>(6)?,
                        r.get::<_, i64>(7)?,
                        vec![
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, String>(2)?,
                            r.get::<_, String>(3)?,
                            r.get::<_, String>(4)?,
                            r.get::<_, i64>(5)?.to_string(),
                            r.get::<_, i64>(6)?.to_string(),
                            r.get::<_, i64>(7)?.to_string(),
                            r.get::<_, i64>(8)?.to_string(),
                        ],
                    ))
                },
            )?;
            let mut rows = Vec::new();
            let mut dalam_daerah_total = 0i64;
            let mut luar_daerah_total = 0i64;
            let mut total_trips_summary = 0i64;
            for (idx, item) in mapped.enumerate() {
                let (dd, ld, tot, vals) = item?;
                dalam_daerah_total += dd;
                luar_daerah_total += ld;
                total_trips_summary += tot;
                let mut row = vec![(idx + 1).to_string()];
                row.extend(vals);
                rows.push(row);
            }
            let total_rows = rows.len();
            let title = if report_type == "employee_total_days" {
                "Laporan Total Hari Perjalanan per Pegawai"
            } else {
                "Laporan Rekap Perjalanan Dinas per Pegawai (Dalam & Luar Daerah)"
            };
            Ok(ReportTableData {
                title: title.to_string(),
                period_label,
                columns: vec![
                    "No".to_string(),
                    "Nama Pegawai".to_string(),
                    "NIP".to_string(),
                    "Jabatan".to_string(),
                    "Bidang".to_string(),
                    "Status".to_string(),
                    "Dalam Daerah".to_string(),
                    "Luar Daerah".to_string(),
                    "Total Perjalanan".to_string(),
                    "Total Hari".to_string(),
                ],
                rows,
                total_rows,
                dalam_daerah_total,
                luar_daerah_total,
                total_trips_summary,
            })
        }
        _ => Err(crate::error::AppError::Validation(format!(
            "Jenis laporan '{}' tidak dikenali",
            report_type
        ))),
    }
}

pub fn build_bpk_report_data(
    conn: &Connection,
    filter: &ReportFilter,
    opd: &OpdSettings,
) -> AppResult<BpkLampiranReportData> {
    let period_label = build_period_label(filter);
    let year_label = filter
        .year
        .map(|y| y.to_string())
        .unwrap_or_else(|| chrono::Datelike::year(&chrono::Local::now()).to_string());

    let year_str = filter.year.map(|y| format!("{:04}", y));
    let start_date = filter
        .start_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let end_date = filter
        .end_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());

    let mut stmt = conn.prepare(
        "SELECT ot.trip_type, ot.assignment_number, ot.assignment_date,
                ot.destination, ot.destination_institution, ot.purpose,
                ot.departure_date, ot.return_date, ot.duration_days,
                e.name, e.name_no_title, COALESCE(e.nip, ''), e.position, e.grade, COALESCE(d.name, ''),
                tp.sppd_number, tp.sppd_date, tp.tbk_number, tp.tbk_date,
                tp.daily_allowance_per_day, tp.daily_allowance, tp.ticket_transport_cost,
                tp.taxi_cost, tp.lodging_cost, tp.representation_cost, tp.vehicle_rental_cost,
                tp.other_cost, tp.total_paid,
                tp.hotel_name, tp.hotel_bill_number, tp.hotel_room_number, tp.hotel_checkin_date, tp.hotel_checkout_date,
                tp.dep_carrier, tp.dep_ticket_number, tp.dep_flight_number, tp.dep_time, tp.dep_seat_number,
                tp.dep_date, tp.dep_origin, tp.dep_destination, tp.dep_price,
                tp.ret_carrier, tp.ret_ticket_number, tp.ret_flight_number, tp.ret_time, tp.ret_seat_number,
                tp.ret_date, tp.ret_origin, tp.ret_destination, tp.ret_price
         FROM trip_participants tp
         JOIN official_trips ot ON ot.id = tp.official_trip_id
         JOIN employees e ON e.id = tp.employee_id
         LEFT JOIN departments d ON d.id = e.department_id
         WHERE ot.deleted_at IS NULL
           AND (?1 IS NULL OR e.id = ?1)
           AND (?2 IS NULL OR e.department_id = ?2)
           AND (?3 IS NULL OR strftime('%Y', ot.departure_date) = ?3)
           AND (?4 IS NULL OR ot.departure_date >= ?4)
           AND (?5 IS NULL OR ot.departure_date <= ?5)
         ORDER BY ot.departure_date ASC, ot.id ASC, tp.id ASC",
    )?;

    let mut luar_daerah_rows = Vec::new();
    let mut dalam_daerah_rows = Vec::new();
    let mut luar_daerah_total = 0i64;
    let mut dalam_daerah_total = 0i64;

    let rows = stmt.query_map(
        params![
            filter.employee_id,
            filter.department_id,
            year_str,
            start_date,
            end_date
        ],
        |r| {
            let trip_type: String = r.get(0)?;
            let assign_no: String = r.get(1)?;
            let assign_date: String = r.get(2)?;
            let destination: String = r.get(3)?;
            let destination_institution: String = r.get(4)?;
            let purpose: String = r.get(5)?;
            let dep_date_trip: String = r.get(6)?;
            let ret_date_trip: String = r.get(7)?;
            let duration_days: i64 = r.get(8)?;
            let emp_name: String = r.get(9)?;
            let emp_name_no_title: String = r.get(10)?;
            let nip: String = r.get(11)?;
            let position: String = r.get(12)?;
            let grade: String = r.get(13)?;
            let dept_name: String = r.get(14)?;

            let sppd_no_raw: String = r.get(15)?;
            let sppd_date_raw: String = r.get(16)?;
            let tbk_number: String = r.get(17)?;
            let tbk_date: String = r.get(18)?;
            let daily_allowance_per_day: i64 = r.get(19)?;
            let daily_allowance: i64 = r.get(20)?;
            let ticket_transport_cost: i64 = r.get(21)?;
            let taxi_cost: i64 = r.get(22)?;
            let lodging_cost: i64 = r.get(23)?;
            let representation_cost: i64 = r.get(24)?;
            let vehicle_rental_cost: i64 = r.get(25)?;
            let other_cost: i64 = r.get(26)?;
            let total_paid_db: i64 = r.get(27)?;

            let display_name = if emp_name_no_title.trim().is_empty() {
                emp_name
            } else {
                emp_name_no_title
            };
            let sppd_number = if sppd_no_raw.trim().is_empty() {
                assign_no
            } else {
                sppd_no_raw
            };
            let sppd_date = if sppd_date_raw.trim().is_empty() {
                assign_date
            } else {
                sppd_date_raw
            };

            Ok((
                trip_type,
                display_name,
                nip,
                position,
                grade,
                purpose,
                dept_name,
                sppd_number,
                sppd_date,
                destination,
                destination_institution,
                dep_date_trip,
                ret_date_trip,
                duration_days,
                tbk_number,
                tbk_date,
                daily_allowance_per_day,
                daily_allowance,
                ticket_transport_cost,
                taxi_cost,
                lodging_cost,
                representation_cost,
                vehicle_rental_cost,
                other_cost,
                total_paid_db,
                r.get::<_, String>(28)?,
                r.get::<_, String>(29)?,
                r.get::<_, String>(30)?,
                r.get::<_, String>(31)?,
                r.get::<_, String>(32)?,
                r.get::<_, String>(33)?,
                r.get::<_, String>(34)?,
                r.get::<_, String>(35)?,
                r.get::<_, String>(36)?,
                r.get::<_, String>(37)?,
                r.get::<_, String>(38)?,
                r.get::<_, String>(39)?,
                r.get::<_, String>(40)?,
                r.get::<_, i64>(41)?,
                r.get::<_, String>(42)?,
                r.get::<_, String>(43)?,
                r.get::<_, String>(44)?,
                r.get::<_, String>(45)?,
                r.get::<_, String>(46)?,
                r.get::<_, String>(47)?,
                r.get::<_, String>(48)?,
                r.get::<_, String>(49)?,
                r.get::<_, i64>(50)?,
            ))
        },
    )?;

    for item in rows {
        let (
            trip_type,
            name_no_title,
            nip,
            position,
            grade,
            purpose,
            department_name,
            sppd_number,
            sppd_date,
            destination,
            destination_institution,
            departure_date,
            return_date,
            duration_days,
            tbk_number,
            tbk_date,
            daily_allowance_per_day,
            daily_allowance,
            ticket_transport_cost,
            taxi_cost,
            lodging_cost,
            representation_cost,
            vehicle_rental_cost,
            other_cost,
            total_paid_db,
            hotel_name,
            hotel_bill_number,
            hotel_room_number,
            hotel_checkin_date,
            hotel_checkout_date,
            dep_carrier,
            dep_ticket_number,
            dep_flight_number,
            dep_time,
            dep_seat_number,
            dep_date,
            dep_origin,
            dep_destination,
            dep_price,
            ret_carrier,
            ret_ticket_number,
            ret_flight_number,
            ret_time,
            ret_seat_number,
            ret_date,
            ret_origin,
            ret_destination,
            ret_price,
        ) = item?;

        if trip_type == "luar_daerah" {
            let computed_total = if total_paid_db > 0 {
                total_paid_db
            } else {
                daily_allowance
                    + ticket_transport_cost
                    + taxi_cost
                    + lodging_cost
                    + representation_cost
                    + vehicle_rental_cost
            };
            luar_daerah_total += computed_total;
            luar_daerah_rows.push(BpkLampiran8aRow {
                no: luar_daerah_rows.len() + 1,
                name_no_title,
                nip,
                position,
                grade,
                purpose,
                department_name,
                sppd_number,
                sppd_date,
                destination,
                destination_institution,
                departure_date,
                return_date,
                duration_days,
                tbk_number,
                tbk_date,
                total_paid: computed_total,
                daily_allowance,
                ticket_transport_cost,
                taxi_cost,
                lodging_cost,
                representation_cost,
                vehicle_rental_cost,
                hotel_name,
                hotel_bill_number,
                hotel_room_number,
                hotel_checkin_date,
                hotel_checkout_date,
                dep_carrier,
                dep_ticket_number,
                dep_flight_number,
                dep_time,
                dep_seat_number,
                dep_date,
                dep_origin,
                dep_destination,
                dep_price,
                ret_carrier,
                ret_ticket_number,
                ret_flight_number,
                ret_time,
                ret_seat_number,
                ret_date,
                ret_origin,
                ret_destination,
                ret_price,
            });
        } else {
            let effective_daily = if daily_allowance > 0 {
                daily_allowance
            } else {
                daily_allowance_per_day * duration_days
            };
            let computed_total = if total_paid_db > 0 {
                total_paid_db
            } else {
                effective_daily + ticket_transport_cost + other_cost
            };
            dalam_daerah_total += computed_total;
            dalam_daerah_rows.push(BpkLampiran8bRow {
                no: dalam_daerah_rows.len() + 1,
                name_no_title,
                nip,
                position,
                grade,
                purpose,
                sppd_number,
                sppd_date,
                destination: if destination_institution.trim().is_empty() {
                    destination
                } else {
                    format!("{} ({})", destination, destination_institution)
                },
                departure_date,
                return_date,
                duration_days,
                tbk_number,
                tbk_date,
                total_paid: computed_total,
                daily_allowance_per_day,
                daily_allowance: effective_daily,
                ticket_transport_cost,
                other_cost,
            });
        }
    }

    Ok(BpkLampiranReportData {
        year_label,
        opd_name: opd.opd_name.clone(),
        period_label,
        luar_daerah_rows,
        luar_daerah_total,
        lra_luar_daerah: opd.lra_luar_daerah,
        selisih_luar_daerah: opd.lra_luar_daerah - luar_daerah_total,
        dalam_daerah_rows,
        dalam_daerah_total,
        lra_dalam_daerah: opd.lra_dalam_daerah,
        selisih_dalam_daerah: opd.lra_dalam_daerah - dalam_daerah_total,
    })
}
