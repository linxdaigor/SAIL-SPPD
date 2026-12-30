use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use calamine::{open_workbook_auto, Data, Reader};
use rusqlite::{params, Connection};
use rust_xlsxwriter::{Format, Workbook};

use crate::error::{AppError, AppResult};
use crate::models::auth::OpdSettings;
use crate::models::import::{
    AmbiguousCandidate, AmbiguousEmployeeMatch, ExcelSheetPreview, ExcelWorkbookInfo,
    ImportColumnMapping, ImportCommitResult, ImportPreviewItem, ImportPreviewResult,
    ImportRowError,
};
use crate::models::report::{BpkLampiran8aRow, BpkLampiran8bRow, BpkLampiranReportData};
use crate::models::trip::TripParticipantDetailInput;
use crate::repositories::activity_repo::log_activity;
use crate::services::export_service;
use crate::utils::date::{
    calculate_inclusive_days, format_dd_mm_yyyy, now_iso, parse_flexible_date,
};

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 {
                format!("{:.0}", f)
            } else {
                f.to_string()
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => {
            if *b {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        Data::DateTime(dt) => {
            let serial = dt.as_f64();
            if serial > 20000.0 && serial < 100000.0 {
                if let Some(base) = chrono::NaiveDate::from_ymd_opt(1899, 12, 30) {
                    if let Some(d) =
                        base.checked_add_signed(chrono::Duration::days(serial.floor() as i64))
                    {
                        return d.format("%Y-%m-%d").to_string();
                    }
                }
            }
            serial.to_string()
        }
        Data::DateTimeIso(s) => s.chars().take(10).collect(),
        Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("{:?}", e),
    }
}

pub fn inspect_workbook(file_path: &str) -> AppResult<ExcelWorkbookInfo> {
    let workbook = open_workbook_auto(file_path)
        .map_err(|e| AppError::Excel(format!("Gagal membuka file Excel: {}", e)))?;
    let sheet_names = workbook.sheet_names().to_vec();
    if sheet_names.is_empty() {
        return Err(AppError::Excel("File Excel tidak memiliki sheet".to_string()));
    }
    Ok(ExcelWorkbookInfo {
        file_path: file_path.to_string(),
        sheet_names,
    })
}

pub fn preview_sheet(file_path: &str, sheet_name: &str) -> AppResult<ExcelSheetPreview> {
    let mut workbook = open_workbook_auto(file_path)
        .map_err(|e| AppError::Excel(format!("Gagal membuka file Excel: {}", e)))?;
    let range = workbook
        .worksheet_range(sheet_name)
        .map_err(|e| AppError::Excel(format!("Sheet '{}' tidak dapat dibaca: {}", sheet_name, e)))?;

    let mut rows_iter = range.rows();
    let Some(header_row) = rows_iter.next() else {
        return Err(AppError::Excel(format!("Sheet '{}' kosong", sheet_name)));
    };

    let headers: Vec<String> = header_row
        .iter()
        .enumerate()
        .map(|(idx, c)| {
            let s = cell_to_string(c);
            if s.is_empty() {
                format!("Kolom_{}", idx + 1)
            } else {
                s
            }
        })
        .collect();

    let mut sample_rows = Vec::new();
    let mut total_rows = 0usize;
    for row in rows_iter {
        let vals: Vec<String> = (0..headers.len())
            .map(|i| row.get(i).map(cell_to_string).unwrap_or_default())
            .collect();
        if vals.iter().all(|v| v.is_empty()) {
            continue;
        }
        total_rows += 1;
        if sample_rows.len() < 15 {
            sample_rows.push(vals);
        }
    }

    Ok(ExcelSheetPreview {
        sheet_name: sheet_name.to_string(),
        headers,
        sample_rows,
        total_rows,
    })
}

fn read_mapped_rows(
    file_path: &str,
    sheet_name: &str,
) -> AppResult<(Vec<String>, Vec<(usize, Vec<String>)>)> {
    let mut workbook = open_workbook_auto(file_path)
        .map_err(|e| AppError::Excel(format!("Gagal membuka file Excel: {}", e)))?;
    let range = workbook
        .worksheet_range(sheet_name)
        .map_err(|e| AppError::Excel(format!("Sheet '{}' tidak dapat dibaca: {}", sheet_name, e)))?;

    let mut rows_iter = range.rows();
    let Some(header_row) = rows_iter.next() else {
        return Err(AppError::Excel(format!("Sheet '{}' kosong", sheet_name)));
    };

    let headers: Vec<String> = header_row
        .iter()
        .enumerate()
        .map(|(idx, c)| {
            let s = cell_to_string(c);
            if s.is_empty() {
                format!("Kolom_{}", idx + 1)
            } else {
                s
            }
        })
        .collect();

    let mut data_rows = Vec::new();
    for (idx, row) in rows_iter.enumerate() {
        let vals: Vec<String> = (0..headers.len())
            .map(|i| row.get(i).map(cell_to_string).unwrap_or_default())
            .collect();
        if vals.iter().all(|v| v.is_empty()) {
            continue;
        }
        data_rows.push((idx + 2, vals)); // 1-based Excel row number (header = row 1)
    }

    Ok((headers, data_rows))
}

fn get_mapped_val(
    row: &[String],
    header_index: &HashMap<String, usize>,
    mapping: &HashMap<String, Option<String>>,
    field: &str,
) -> String {
    let Some(Some(col_name)) = mapping.get(field) else {
        return String::new();
    };
    let Some(&idx) = header_index.get(col_name) else {
        return String::new();
    };
    row.get(idx).cloned().unwrap_or_default().trim().to_string()
}

fn parse_bool_active(raw: &str) -> Result<bool, String> {
    let v = raw.trim().to_lowercase();
    if v.is_empty()
        || v == "aktif"
        || v == "active"
        || v == "ya"
        || v == "yes"
        || v == "1"
        || v == "true"
    {
        Ok(true)
    } else if v == "nonaktif"
        || v == "tidak aktif"
        || v == "inactive"
        || v == "tidak"
        || v == "no"
        || v == "0"
        || v == "false"
    {
        Ok(false)
    } else {
        Err(format!("Status '{}' tidak dikenali (gunakan Aktif/Nonaktif)", raw))
    }
}

fn normalize_trip_type(raw: &str) -> Result<String, String> {
    let v = raw.trim().to_lowercase().replace('_', " ");
    match v.as_str() {
        "dalam daerah" | "dalam" | "dd" | "lokal" => Ok("dalam_daerah".to_string()),
        "luar daerah" | "luar" | "ld" => Ok("luar_daerah".to_string()),
        _ => Err(format!(
            "Jenis perjalanan '{}' tidak valid (gunakan 'Dalam Daerah' atau 'Luar Daerah')",
            raw
        )),
    }
}

struct PreparedEmployeeRow {
    row_number: usize,
    nip: Option<String>,
    name: String,
    position: String,
    rank: String,
    grade: String,
    department_name: Option<String>,
    is_active: bool,
}

struct PreparedTripGroup {
    assignment_number: String,
    assignment_date: String,
    trip_type: String,
    destination: String,
    purpose: String,
    departure_date: String,
    return_date: String,
    duration_days: i64,
    notes: String,
    participant_ids: Vec<i64>,
}

struct EmployeeLookup {
    id: i64,
    nip: Option<String>,
    name: String,
    position: String,
    department_name: Option<String>,
    is_active: bool,
}

fn load_employee_lookups(conn: &Connection) -> AppResult<Vec<EmployeeLookup>> {
    let mut stmt = conn.prepare(
        "SELECT e.id, e.nip, e.name, e.position, d.name, e.is_active
         FROM employees e
         LEFT JOIN departments d ON d.id = e.department_id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(EmployeeLookup {
            id: r.get(0)?,
            nip: r.get(1)?,
            name: r.get(2)?,
            position: r.get(3)?,
            department_name: r.get(4)?,
            is_active: r.get::<_, i64>(5)? != 0,
        })
    })?;
    let mut list = Vec::new();
    for r in rows {
        list.push(r?);
    }
    Ok(list)
}

pub fn preview_import(
    conn: &Connection,
    file_path: &str,
    config: &ImportColumnMapping,
) -> AppResult<ImportPreviewResult> {
    if config.mode == "bpk_lampiran" {
        return preview_bpk_import(conn, file_path);
    }

    let (headers, rows) = read_mapped_rows(file_path, &config.sheet_name)?;
    let header_index: HashMap<String, usize> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| (h.clone(), i))
        .collect();

    if config.mode == "employees" {
        let mut existing_nips: HashSet<String> = HashSet::new();
        {
            let mut stmt = conn.prepare("SELECT nip FROM employees WHERE nip IS NOT NULL")?;
            let db_nips = stmt.query_map([], |r| r.get::<_, String>(0))?;
            for n in db_nips {
                existing_nips.insert(n?.trim().to_string());
            }
        }
        let mut seen_file_nips: HashSet<String> = HashSet::new();
        let mut errors = Vec::new();
        let mut preview_items = Vec::new();
        let mut valid_count = 0usize;

        for (row_num, row) in &rows {
            let name = get_mapped_val(row, &header_index, &config.mapping, "name");
            let nip_raw = get_mapped_val(row, &header_index, &config.mapping, "nip");
            let nip = if nip_raw.is_empty() {
                None
            } else {
                Some(nip_raw.clone())
            };
            let dept = get_mapped_val(row, &header_index, &config.mapping, "department");
            let status_raw = get_mapped_val(row, &header_index, &config.mapping, "isActive");

            let mut row_err = false;
            if name.is_empty() {
                errors.push(ImportRowError {
                    row_number: *row_num,
                    field: "Nama".to_string(),
                    message: "Nama pegawai wajib diisi".to_string(),
                });
                row_err = true;
            }
            if let Some(ref n) = nip {
                if existing_nips.contains(n) {
                    errors.push(ImportRowError {
                        row_number: *row_num,
                        field: "NIP".to_string(),
                        message: format!("NIP '{}' sudah terdaftar di database", n),
                    });
                    row_err = true;
                } else if !seen_file_nips.insert(n.clone()) {
                    errors.push(ImportRowError {
                        row_number: *row_num,
                        field: "NIP".to_string(),
                        message: format!("NIP '{}' duplikat di dalam file Excel", n),
                    });
                    row_err = true;
                }
            }
            if let Err(msg) = parse_bool_active(&status_raw) {
                errors.push(ImportRowError {
                    row_number: *row_num,
                    field: "Status".to_string(),
                    message: msg,
                });
                row_err = true;
            }

            if !row_err {
                valid_count += 1;
            }
            preview_items.push(ImportPreviewItem {
                row_number: *row_num,
                summary: format!(
                    "{} ({}) — {}",
                    if name.is_empty() { "(Tanpa Nama)" } else { &name },
                    nip.as_deref().unwrap_or("Tanpa NIP"),
                    if dept.is_empty() { "Tanpa Bidang" } else { &dept }
                ),
                status: if row_err {
                    "error".to_string()
                } else {
                    "valid".to_string()
                },
            });
        }

        return Ok(ImportPreviewResult {
            mode: config.mode.clone(),
            total_rows: rows.len(),
            valid_count,
            error_count: errors.len(),
            ambiguous_count: 0,
            preview_items,
            errors,
            ambiguous_matches: Vec::new(),
            grouped_trip_count: 0,
        });
    }

    // Mode: trips
    let (_, errors, ambiguous_matches, preview_items, grouped, valid_count) =
        validate_and_group_trips(conn, &header_index, &rows, config)?;

    Ok(ImportPreviewResult {
        mode: config.mode.clone(),
        total_rows: rows.len(),
        valid_count,
        error_count: errors.len(),
        ambiguous_count: ambiguous_matches.len(),
        preview_items,
        errors,
        ambiguous_matches,
        grouped_trip_count: grouped.len(),
    })
}

fn validate_and_group_trips(
    conn: &Connection,
    header_index: &HashMap<String, usize>,
    rows: &[(usize, Vec<String>)],
    config: &ImportColumnMapping,
) -> AppResult<(
    bool,
    Vec<ImportRowError>,
    Vec<AmbiguousEmployeeMatch>,
    Vec<ImportPreviewItem>,
    Vec<PreparedTripGroup>,
    usize,
)> {
    let employees = load_employee_lookups(conn)?;
    let mut by_nip: HashMap<String, &EmployeeLookup> = HashMap::new();
    let mut by_name: HashMap<String, Vec<&EmployeeLookup>> = HashMap::new();
    let mut by_id: HashMap<i64, &EmployeeLookup> = HashMap::new();

    for emp in &employees {
        by_id.insert(emp.id, emp);
        if let Some(ref nip) = emp.nip {
            by_nip.insert(nip.trim().to_string(), emp);
        }
        by_name
            .entry(emp.name.trim().to_lowercase())
            .or_default()
            .push(emp);
    }

    let mut existing_trip_numbers: HashSet<String> = HashSet::new();
    {
        let mut stmt = conn.prepare("SELECT LOWER(TRIM(assignment_number)) FROM official_trips")?;
        let db_nums = stmt.query_map([], |r| r.get::<_, String>(0))?;
        for n in db_nums {
            existing_trip_numbers.insert(n?);
        }
    }

    let resolutions = config.resolutions.as_ref();
    let mut errors = Vec::new();
    let mut ambiguous_matches = Vec::new();
    let mut preview_items = Vec::new();
    let mut valid_count = 0usize;

    struct RawTripRow {
        row_number: usize,
        assignment_number: String,
        assignment_date: String,
        trip_type: String,
        destination: String,
        purpose: String,
        departure_date: String,
        return_date: String,
        duration_days: i64,
        notes: String,
        employee_id: i64,
    }

    let mut valid_rows: Vec<RawTripRow> = Vec::new();

    for (row_num, row) in rows {
        let assign_no = get_mapped_val(row, header_index, &config.mapping, "assignmentNumber");
        let assign_date_raw = get_mapped_val(row, header_index, &config.mapping, "assignmentDate");
        let trip_type_raw = get_mapped_val(row, header_index, &config.mapping, "tripType");
        let destination = get_mapped_val(row, header_index, &config.mapping, "destination");
        let purpose = get_mapped_val(row, header_index, &config.mapping, "purpose");
        let dep_raw = get_mapped_val(row, header_index, &config.mapping, "departureDate");
        let ret_raw = get_mapped_val(row, header_index, &config.mapping, "returnDate");
        let notes = get_mapped_val(row, header_index, &config.mapping, "notes");
        let p_nip = get_mapped_val(row, header_index, &config.mapping, "participantNip");
        let p_name = get_mapped_val(row, header_index, &config.mapping, "participantName");

        let mut row_has_error = false;
        let mut row_ambiguous = false;

        if assign_no.is_empty() {
            errors.push(ImportRowError {
                row_number: *row_num,
                field: "Nomor Surat Tugas".to_string(),
                message: "Nomor surat tugas wajib diisi".to_string(),
            });
            row_has_error = true;
        } else if existing_trip_numbers.contains(&assign_no.to_lowercase()) {
            errors.push(ImportRowError {
                row_number: *row_num,
                field: "Nomor Surat Tugas".to_string(),
                message: format!("Nomor surat tugas '{}' sudah ada di database (duplikat ditolak)", assign_no),
            });
            row_has_error = true;
        }

        let assign_date = match parse_flexible_date(&assign_date_raw, "Tanggal surat tugas") {
            Ok(d) => d.format("%Y-%m-%d").to_string(),
            Err(e) => {
                errors.push(ImportRowError {
                    row_number: *row_num,
                    field: "Tanggal Surat".to_string(),
                    message: e.to_string(),
                });
                row_has_error = true;
                String::new()
            }
        };

        let trip_type = match normalize_trip_type(&trip_type_raw) {
            Ok(t) => t,
            Err(msg) => {
                errors.push(ImportRowError {
                    row_number: *row_num,
                    field: "Jenis Perjalanan".to_string(),
                    message: msg,
                });
                row_has_error = true;
                String::new()
            }
        };

        if destination.is_empty() {
            errors.push(ImportRowError {
                row_number: *row_num,
                field: "Tujuan".to_string(),
                message: "Tujuan wajib diisi".to_string(),
            });
            row_has_error = true;
        }
        if purpose.is_empty() {
            errors.push(ImportRowError {
                row_number: *row_num,
                field: "Keperluan".to_string(),
                message: "Maksud/keperluan wajib diisi".to_string(),
            });
            row_has_error = true;
        }

        let dep_date_opt = match parse_flexible_date(&dep_raw, "Tanggal berangkat") {
            Ok(d) => Some(d),
            Err(e) => {
                errors.push(ImportRowError {
                    row_number: *row_num,
                    field: "Tanggal Berangkat".to_string(),
                    message: e.to_string(),
                });
                row_has_error = true;
                None
            }
        };
        let ret_date_opt = match parse_flexible_date(&ret_raw, "Tanggal kembali") {
            Ok(d) => Some(d),
            Err(e) => {
                errors.push(ImportRowError {
                    row_number: *row_num,
                    field: "Tanggal Kembali".to_string(),
                    message: e.to_string(),
                });
                row_has_error = true;
                None
            }
        };

        let mut duration = 0i64;
        if let (Some(d1), Some(d2)) = (dep_date_opt, ret_date_opt) {
            match calculate_inclusive_days(d1, d2) {
                Ok(days) => duration = days,
                Err(e) => {
                    errors.push(ImportRowError {
                        row_number: *row_num,
                        field: "Tanggal Kembali".to_string(),
                        message: e.to_string(),
                    });
                    row_has_error = true;
                }
            }
        }

        // Match employee: NIP first, then Name, then resolution override
        let mut resolved_emp_id: Option<i64> = None;
        if let Some(res_map) = resolutions {
            if let Some(&eid) = res_map.get(&row_num.to_string()) {
                if let Some(emp) = by_id.get(&eid) {
                    if !emp.is_active {
                        errors.push(ImportRowError {
                            row_number: *row_num,
                            field: "Peserta".to_string(),
                            message: format!("Pegawai '{}' berstatus nonaktif", emp.name),
                        });
                        row_has_error = true;
                    } else {
                        resolved_emp_id = Some(emp.id);
                    }
                }
            }
        }

        if resolved_emp_id.is_none() && !row_has_error {
            if !p_nip.is_empty() {
                if let Some(emp) = by_nip.get(&p_nip) {
                    if !emp.is_active {
                        errors.push(ImportRowError {
                            row_number: *row_num,
                            field: "Peserta".to_string(),
                            message: format!("Pegawai '{}' (NIP {}) berstatus nonaktif", emp.name, p_nip),
                        });
                        row_has_error = true;
                    } else {
                        resolved_emp_id = Some(emp.id);
                    }
                } else if p_name.is_empty() {
                    errors.push(ImportRowError {
                        row_number: *row_num,
                        field: "Peserta".to_string(),
                        message: format!("NIP peserta '{}' tidak ditemukan di master pegawai", p_nip),
                    });
                    row_has_error = true;
                }
            }
        }

        if resolved_emp_id.is_none() && !row_has_error {
            if p_name.is_empty() {
                errors.push(ImportRowError {
                    row_number: *row_num,
                    field: "Peserta".to_string(),
                    message: "NIP atau Nama pegawai peserta wajib diisi".to_string(),
                });
                row_has_error = true;
            } else if let Some(matches) = by_name.get(&p_name.to_lowercase()) {
                if matches.len() == 1 {
                    let emp = matches[0];
                    if !emp.is_active {
                        errors.push(ImportRowError {
                            row_number: *row_num,
                            field: "Peserta".to_string(),
                            message: format!("Pegawai '{}' berstatus nonaktif", emp.name),
                        });
                        row_has_error = true;
                    } else {
                        resolved_emp_id = Some(emp.id);
                    }
                } else {
                    row_ambiguous = true;
                    ambiguous_matches.push(AmbiguousEmployeeMatch {
                        row_number: *row_num,
                        input_name: p_name.clone(),
                        candidates: matches
                            .iter()
                            .map(|m| AmbiguousCandidate {
                                employee_id: m.id,
                                name: m.name.clone(),
                                nip: m.nip.clone(),
                                position: m.position.clone(),
                                department_name: m.department_name.clone(),
                            })
                            .collect(),
                    });
                }
            } else {
                errors.push(ImportRowError {
                    row_number: *row_num,
                    field: "Peserta".to_string(),
                    message: format!("Pegawai '{}' tidak ditemukan di master pegawai", p_name),
                });
                row_has_error = true;
            }
        }

        let status = if row_has_error {
            "error"
        } else if row_ambiguous {
            "ambiguous"
        } else {
            valid_count += 1;
            if let (Some(eid), Some(d1), Some(d2)) = (resolved_emp_id, dep_date_opt, ret_date_opt) {
                valid_rows.push(RawTripRow {
                    row_number: *row_num,
                    assignment_number: assign_no.clone(),
                    assignment_date: assign_date,
                    trip_type,
                    destination: destination.clone(),
                    purpose,
                    departure_date: d1.format("%Y-%m-%d").to_string(),
                    return_date: d2.format("%Y-%m-%d").to_string(),
                    duration_days: duration,
                    notes,
                    employee_id: eid,
                });
            }
            "valid"
        };

        preview_items.push(ImportPreviewItem {
            row_number: *row_num,
            summary: format!(
                "{} -> {} | Peserta: {}",
                if assign_no.is_empty() { "-" } else { &assign_no },
                if destination.is_empty() { "-" } else { &destination },
                if !p_name.is_empty() {
                    &p_name
                } else if !p_nip.is_empty() {
                    &p_nip
                } else {
                    "-"
                }
            ),
            status: status.to_string(),
        });
    }

    // Group valid rows by assignment_number (case-insensitive key, preserve original casing)
    let mut grouped_map: BTreeMap<String, PreparedTripGroup> = BTreeMap::new();
    for r in valid_rows {
        let key = r.assignment_number.to_lowercase();
        if let Some(existing) = grouped_map.get_mut(&key) {
            if existing.departure_date != r.departure_date
                || existing.return_date != r.return_date
                || existing.destination != r.destination
                || existing.trip_type != r.trip_type
            {
                errors.push(ImportRowError {
                    row_number: r.row_number,
                    field: "Konsistensi Surat Tugas".to_string(),
                    message: format!(
                        "Baris dengan nomor '{}' memiliki tanggal/tujuan/jenis berbeda dengan baris sebelumnya",
                        r.assignment_number
                    ),
                });
            } else if !existing.participant_ids.contains(&r.employee_id) {
                existing.participant_ids.push(r.employee_id);
            }
        } else {
            grouped_map.insert(
                key,
                PreparedTripGroup {
                    assignment_number: r.assignment_number,
                    assignment_date: r.assignment_date,
                    trip_type: r.trip_type,
                    destination: r.destination,
                    purpose: r.purpose,
                    departure_date: r.departure_date,
                    return_date: r.return_date,
                    duration_days: r.duration_days,
                    notes: r.notes,
                    participant_ids: vec![r.employee_id],
                },
            );
        }
    }

    let ok = errors.is_empty() && ambiguous_matches.is_empty();
    let grouped: Vec<PreparedTripGroup> = grouped_map.into_values().collect();

    // Reject overlapping trips for the same employee (against DB and within the same Excel batch)
    let mut errors = errors;
    if ambiguous_matches.is_empty() {
        let mut db_stmt = conn.prepare(
            "SELECT ot.assignment_number, ot.departure_date, ot.return_date
             FROM trip_participants tp
             JOIN official_trips ot ON ot.id = tp.official_trip_id
             WHERE tp.employee_id = ?1 AND ot.deleted_at IS NULL
               AND ot.departure_date <= ?3 AND ot.return_date >= ?2",
        )?;
        let mut batch_ranges: HashMap<i64, Vec<(String, String, String)>> = HashMap::new();
        for g in &grouped {
            for &eid in &g.participant_ids {
                let emp_name = by_id
                    .get(&eid)
                    .map(|e| e.name.as_str())
                    .unwrap_or("Pegawai");
                let conflicts: Vec<(String, String, String)> = db_stmt
                    .query_map(params![eid, g.departure_date, g.return_date], |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                    })?
                    .filter_map(Result::ok)
                    .collect();
                for (c_no, c_dep, c_ret) in conflicts {
                    errors.push(ImportRowError {
                        row_number: 0,
                        field: "Jadwal Tumpang Tindih".to_string(),
                        message: format!(
                            "{} pada ST '{}' ({} s.d. {}) bentrok dengan ST '{}' ({} s.d. {}) di database",
                            emp_name,
                            g.assignment_number,
                            format_dd_mm_yyyy(&g.departure_date),
                            format_dd_mm_yyyy(&g.return_date),
                            c_no,
                            format_dd_mm_yyyy(&c_dep),
                            format_dd_mm_yyyy(&c_ret)
                        ),
                    });
                }
                let entry = batch_ranges.entry(eid).or_default();
                for (prev_no, prev_dep, prev_ret) in entry.iter() {
                    if *prev_dep <= g.return_date && *prev_ret >= g.departure_date {
                        errors.push(ImportRowError {
                            row_number: 0,
                            field: "Jadwal Tumpang Tindih".to_string(),
                            message: format!(
                                "{} bentrok di dalam file Excel antara ST '{}' ({} s.d. {}) dan ST '{}' ({} s.d. {})",
                                emp_name,
                                prev_no,
                                format_dd_mm_yyyy(prev_dep),
                                format_dd_mm_yyyy(prev_ret),
                                g.assignment_number,
                                format_dd_mm_yyyy(&g.departure_date),
                                format_dd_mm_yyyy(&g.return_date)
                            ),
                        });
                    }
                }
                entry.push((
                    g.assignment_number.clone(),
                    g.departure_date.clone(),
                    g.return_date.clone(),
                ));
            }
        }
    }

    let ok = ok && errors.is_empty();
    Ok((
        ok,
        errors,
        ambiguous_matches,
        preview_items,
        grouped,
        valid_count,
    ))
}

pub fn write_error_report(errors: &[ImportRowError], dir: &Path) -> AppResult<String> {
    let filename = format!(
        "import_errors_{}.csv",
        chrono::Local::now().format("%Y%m%d_%H%M%S")
    );
    let path = dir.join(filename);
    let mut wtr = csv::Writer::from_path(&path)
        .map_err(|e| AppError::Export(format!("Gagal menulis laporan error: {}", e)))?;
    wtr.write_record(["Baris Excel", "Kolom/Field", "Keterangan Error"])
        .map_err(|e| AppError::Export(e.to_string()))?;
    for err in errors {
        wtr.write_record([
            err.row_number.to_string(),
            err.field.clone(),
            err.message.clone(),
        ])
        .map_err(|e| AppError::Export(e.to_string()))?;
    }
    wtr.flush().map_err(|e| AppError::Export(e.to_string()))?;
    Ok(path.to_string_lossy().to_string())
}

pub fn commit_import(
    conn: &mut Connection,
    file_path: &str,
    config: &ImportColumnMapping,
    user_id: Option<i64>,
    imports_dir: &Path,
) -> AppResult<ImportCommitResult> {
    if config.mode == "bpk_lampiran" {
        return commit_bpk_import(conn, file_path, user_id, imports_dir);
    }

    let (headers, rows) = read_mapped_rows(file_path, &config.sheet_name)?;
    if rows.is_empty() {
        return Err(AppError::Validation("Tidak ada baris data untuk diimpor".to_string()));
    }
    let header_index: HashMap<String, usize> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| (h.clone(), i))
        .collect();

    let now = now_iso();

    if config.mode == "employees" {
        let preview = preview_import(conn, file_path, config)?;
        if !preview.errors.is_empty() {
            let err_path = write_error_report(&preview.errors, imports_dir)?;
            return Err(AppError::Validation(format!(
                "Terdapat {} kesalahan validasi. Laporan error disimpan di: {}",
                preview.errors.len(),
                err_path
            )));
        }

        let mut prepared = Vec::new();
        for (row_num, row) in &rows {
            let name = get_mapped_val(row, &header_index, &config.mapping, "name");
            let nip_raw = get_mapped_val(row, &header_index, &config.mapping, "nip");
            let position = get_mapped_val(row, &header_index, &config.mapping, "position");
            let rank = get_mapped_val(row, &header_index, &config.mapping, "rank");
            let grade = get_mapped_val(row, &header_index, &config.mapping, "grade");
            let dept = get_mapped_val(row, &header_index, &config.mapping, "department");
            let status_raw = get_mapped_val(row, &header_index, &config.mapping, "isActive");
            let is_active = parse_bool_active(&status_raw).map_err(AppError::Validation)?;
            prepared.push(PreparedEmployeeRow {
                row_number: *row_num,
                nip: if nip_raw.is_empty() { None } else { Some(nip_raw) },
                name,
                position,
                rank,
                grade,
                department_name: if dept.is_empty() { None } else { Some(dept) },
                is_active,
            });
        }

        let tx = conn.transaction()?;
        let mut dept_cache: HashMap<String, i64> = HashMap::new();
        {
            let mut stmt = tx.prepare("SELECT id, LOWER(TRIM(name)) FROM departments")?;
            let existing = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for item in existing {
                let (id, name) = item?;
                dept_cache.insert(name, id);
            }
        }

        let mut count = 0usize;
        for emp in prepared {
            let _ = emp.row_number;
            let dept_id = if let Some(ref dname) = emp.department_name {
                let key = dname.trim().to_lowercase();
                if let Some(&id) = dept_cache.get(&key) {
                    Some(id)
                } else {
                    tx.execute(
                        "INSERT INTO departments (name, description, is_active, created_at, updated_at)
                         VALUES (?1, '', 1, ?2, ?2)",
                        params![dname.trim(), now],
                    )?;
                    let id = tx.last_insert_rowid();
                    dept_cache.insert(key, id);
                    Some(id)
                }
            } else {
                None
            };

            tx.execute(
                "INSERT INTO employees (nip, name, position, rank, grade, department_id, is_active, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
                params![
                    emp.nip,
                    emp.name,
                    emp.position,
                    emp.rank,
                    emp.grade,
                    dept_id,
                    if emp.is_active { 1 } else { 0 },
                    now
                ],
            )?;
            count += 1;
        }

        log_activity(
            &tx,
            user_id,
            "IMPORT_EMPLOYEES",
            "employees",
            None,
            &format!("Mengimpor {} data pegawai dari Excel", count),
        )?;
        tx.commit()?;

        return Ok(ImportCommitResult {
            mode: "employees".to_string(),
            imported_count: count,
            participant_links_created: 0,
            error_report_path: None,
        });
    }

    // Mode: trips
    let (ok, errors, ambiguous, _, grouped, _) =
        validate_and_group_trips(conn, &header_index, &rows, config)?;
    if !ambiguous.is_empty() {
        return Err(AppError::Validation(format!(
            "Masih terdapat {} nama pegawai ambigu yang perlu dikonfirmasi operator",
            ambiguous.len()
        )));
    }
    if !ok {
        let err_path = write_error_report(&errors, imports_dir)?;
        return Err(AppError::Validation(format!(
            "Terdapat {} kesalahan validasi. Laporan error disimpan di: {}",
            errors.len(),
            err_path
        )));
    }

    let tx = conn.transaction()?;
    let mut imported_trips = 0usize;
    let mut participant_links = 0usize;

    for g in grouped {
        tx.execute(
            "INSERT INTO official_trips (
                assignment_number, assignment_date, trip_type, destination, purpose,
                departure_date, return_date, duration_days, notes, created_by, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
            params![
                g.assignment_number,
                g.assignment_date,
                g.trip_type,
                g.destination,
                g.purpose,
                g.departure_date,
                g.return_date,
                g.duration_days,
                g.notes,
                user_id,
                now
            ],
        )?;
        let trip_id = tx.last_insert_rowid();
        for eid in g.participant_ids {
            tx.execute(
                "INSERT INTO trip_participants (official_trip_id, employee_id, created_at)
                 VALUES (?1, ?2, ?3)",
                params![trip_id, eid, now],
            )?;
            participant_links += 1;
        }
        imported_trips += 1;
    }

    log_activity(
        &tx,
        user_id,
        "IMPORT_TRIPS",
        "official_trips",
        None,
        &format!(
            "Mengimpor {} surat tugas ({} peserta) dari Excel",
            imported_trips, participant_links
        ),
    )?;
    tx.commit()?;

    Ok(ImportCommitResult {
        mode: "trips".to_string(),
        imported_count: imported_trips,
        participant_links_created: participant_links,
        error_report_path: None,
    })
}

pub fn generate_import_template(mode: &str, dest_path: &str) -> AppResult<String> {
    if mode == "bpk_lampiran" {
        let sample_bpk = BpkLampiranReportData {
            year_label: chrono::Datelike::year(&chrono::Local::now()).to_string(),
            opd_name: "Badan Pengelolaan Keuangan dan Aset Daerah".to_string(),
            period_label: "Tahun Berjalan".to_string(),
            luar_daerah_rows: vec![BpkLampiran8aRow {
                no: 1,
                name_no_title: "BUDI SANTOSO".to_string(),
                nip: "198501012010011001".to_string(),
                position: "Analis Keuangan".to_string(),
                grade: "III/c".to_string(),
                purpose: "Koordinasi Penyusunan APBD".to_string(),
                department_name: "Bidang Anggaran".to_string(),
                sppd_number: "900/1/4.4.03/2026".to_string(),
                sppd_date: "2026-02-02".to_string(),
                destination: "Jakarta".to_string(),
                destination_institution: "Kementerian Dalam Negeri".to_string(),
                departure_date: "2026-02-03".to_string(),
                return_date: "2026-02-05".to_string(),
                duration_days: 3,
                tbk_number: "00008".to_string(),
                tbk_date: "2026-02-06".to_string(),
                total_paid: 4_336_595,
                daily_allowance: 1_590_000,
                ticket_transport_cost: 2_151_395,
                taxi_cost: 0,
                lodging_cost: 595_200,
                representation_cost: 0,
                vehicle_rental_cost: 0,
                hotel_name: "Hotel Contoh".to_string(),
                hotel_bill_number: "INV-001".to_string(),
                hotel_room_number: "401".to_string(),
                hotel_checkin_date: "2026-02-03".to_string(),
                hotel_checkout_date: "2026-02-05".to_string(),
                dep_carrier: "Batik Air".to_string(),
                dep_ticket_number: "1105694600".to_string(),
                dep_flight_number: "ID 6825".to_string(),
                dep_time: "11.45".to_string(),
                dep_seat_number: "8C".to_string(),
                dep_date: "2026-02-03".to_string(),
                dep_origin: "Tanjungpinang".to_string(),
                dep_destination: "Jakarta".to_string(),
                dep_price: 1_165_067,
                ret_carrier: "Batik Air".to_string(),
                ret_ticket_number: "1106161984".to_string(),
                ret_flight_number: "ID 6824".to_string(),
                ret_time: "09.20".to_string(),
                ret_seat_number: "18A".to_string(),
                ret_date: "2026-02-05".to_string(),
                ret_origin: "Jakarta".to_string(),
                ret_destination: "Tanjungpinang".to_string(),
                ret_price: 986_328,
            }],
            luar_daerah_total: 4_336_595,
            lra_luar_daerah: 4_336_595,
            selisih_luar_daerah: 0,
            dalam_daerah_rows: vec![BpkLampiran8bRow {
                no: 1,
                name_no_title: "SITI AMINAH".to_string(),
                nip: "199005122015032001".to_string(),
                position: "Bendahara".to_string(),
                grade: "III/b".to_string(),
                purpose: "Monitoring Aset Daerah".to_string(),
                sppd_number: "900/2/4.4.03/2026".to_string(),
                sppd_date: "2026-02-10".to_string(),
                destination: "Kecamatan Timur".to_string(),
                departure_date: "2026-02-10".to_string(),
                return_date: "2026-02-10".to_string(),
                duration_days: 1,
                tbk_number: "00012".to_string(),
                tbk_date: "2026-02-11".to_string(),
                total_paid: 250_000,
                daily_allowance_per_day: 150_000,
                daily_allowance: 150_000,
                ticket_transport_cost: 100_000,
                other_cost: 0,
            }],
            dalam_daerah_total: 250_000,
            lra_dalam_daerah: 250_000,
            selisih_dalam_daerah: 0,
        };
        let dummy_opd = OpdSettings {
            opd_name: "Badan Pengelolaan Keuangan dan Aset Daerah".to_string(),
            opd_short_name: "BKAD".to_string(),
            address: String::new(),
            city: "Tanjungpinang".to_string(),
            phone: String::new(),
            email: String::new(),
            logo_path: None,
            logo_data_url: None,
            signer_name: String::new(),
            signer_nip: String::new(),
            signer_title: "Kepala BKAD".to_string(),
            lra_luar_daerah: 4_336_595,
            lra_dalam_daerah: 250_000,
            updated_at: String::new(),
        };
        export_service::export_bpk_to_xlsx(&sample_bpk, &dummy_opd, dest_path)?;
        return Ok(dest_path.to_string());
    }

    let mut workbook = Workbook::new();
    let header_fmt = Format::new()
        .set_bold()
        .set_background_color(rust_xlsxwriter::Color::RGB(0x7A0C1E))
        .set_font_color(rust_xlsxwriter::Color::White);

    if mode == "employees" {
        let ws = workbook.add_worksheet();
        ws.set_name("Template_Pegawai")
            .map_err(|e| AppError::Export(e.to_string()))?;
        let headers = [
            "NIP",
            "Nama",
            "Jabatan",
            "Pangkat",
            "Golongan",
            "Bidang",
            "Status",
        ];
        for (c, h) in headers.iter().enumerate() {
            ws.write_string_with_format(0, c as u16, *h, &header_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.set_column_width(c as u16, 22)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }
        let sample = [
            "198501012010011001",
            "Budi Santoso, S.E.",
            "Analis Keuangan",
            "Penata",
            "III/c",
            "Bidang Anggaran",
            "Aktif",
        ];
        for (c, v) in sample.iter().enumerate() {
            ws.write_string(1, c as u16, *v)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }
    } else {
        let ws = workbook.add_worksheet();
        ws.set_name("Template_Surat_Tugas")
            .map_err(|e| AppError::Export(e.to_string()))?;
        let headers = [
            "Nomor Surat Tugas",
            "Tanggal Surat Tugas",
            "Jenis Perjalanan",
            "Tujuan",
            "Keperluan",
            "Tanggal Berangkat",
            "Tanggal Kembali",
            "NIP Peserta",
            "Nama Peserta",
            "Catatan",
        ];
        for (c, h) in headers.iter().enumerate() {
            ws.write_string_with_format(0, c as u16, *h, &header_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.set_column_width(c as u16, 22)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }
        let sample1 = [
            "090/001/BKAD/2026",
            "2026-02-02",
            "Luar Daerah",
            "Jakarta",
            "Koordinasi Penyusunan APBD",
            "2026-02-03",
            "2026-02-05",
            "198501012010011001",
            "Budi Santoso, S.E.",
            "Contoh baris peserta 1",
        ];
        let sample2 = [
            "090/001/BKAD/2026",
            "2026-02-02",
            "Luar Daerah",
            "Jakarta",
            "Koordinasi Penyusunan APBD",
            "2026-02-03",
            "2026-02-05",
            "",
            "Siti Aminah",
            "Nomor sama = peserta kedua pada ST yang sama",
        ];
        for (c, v) in sample1.iter().enumerate() {
            ws.write_string(1, c as u16, *v)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }
        for (c, v) in sample2.iter().enumerate() {
            ws.write_string(2, c as u16, *v)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }
    }

    workbook
        .save(dest_path)
        .map_err(|e| AppError::Export(format!("Gagal menyimpan template Excel: {}", e)))?;
    Ok(dest_path.to_string())
}

// =========================================================================
// BPK Lampiran 8a & 8b 2-Sheet Importer
// =========================================================================

fn bpk_clean_str(cell: Option<&Data>) -> String {
    let Some(c) = cell else {
        return String::new();
    };
    let s = cell_to_string(c);
    let trimmed = s.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("null")
        || trimmed == "-"
    {
        String::new()
    } else {
        trimmed.to_string()
    }
}

fn bpk_parse_money(cell: Option<&Data>) -> i64 {
    let Some(c) = cell else {
        return 0;
    };
    match c {
        Data::Empty => 0,
        Data::Float(f) => f.round() as i64,
        Data::Int(i) => *i,
        _ => {
            let s = bpk_clean_str(Some(c));
            if s.is_empty() {
                return 0;
            }
            let digits: String = s
                .chars()
                .filter(|ch| ch.is_ascii_digit() || *ch == '-')
                .collect();
            digits.parse::<i64>().unwrap_or(0)
        }
    }
}

fn bpk_parse_date(
    cell: Option<&Data>,
    required: bool,
    field_name: &str,
) -> Result<String, String> {
    let Some(c) = cell else {
        return if required {
            Err(format!("{} wajib diisi", field_name))
        } else {
            Ok(String::new())
        };
    };
    match c {
        Data::DateTime(dt) => {
            let serial = dt.as_f64();
            if serial > 20000.0 && serial < 100000.0 {
                if let Some(base) = chrono::NaiveDate::from_ymd_opt(1899, 12, 30) {
                    if let Some(d) =
                        base.checked_add_signed(chrono::Duration::days(serial.floor() as i64))
                    {
                        return Ok(d.format("%Y-%m-%d").to_string());
                    }
                }
            }
            if required {
                Err(format!("{} tidak valid", field_name))
            } else {
                Ok(String::new())
            }
        }
        _ => {
            let raw = bpk_clean_str(Some(c));
            if raw.is_empty() {
                if required {
                    Err(format!("{} wajib diisi", field_name))
                } else {
                    Ok(String::new())
                }
            } else {
                parse_flexible_date(&raw, field_name)
                    .map(|d| d.format("%Y-%m-%d").to_string())
                    .map_err(|e| e.to_string())
            }
        }
    }
}

fn find_bpk_data_start(rows: &[&[Data]], default_start: usize) -> usize {
    for (idx, row) in rows.iter().enumerate().take(20) {
        let c0 = row.first().map(cell_to_string).unwrap_or_default();
        let c1 = row.get(1).map(cell_to_string).unwrap_or_default();
        let c2 = row.get(2).map(cell_to_string).unwrap_or_default();
        if c0.trim() == "1" && c1.trim() == "2" && c2.trim() == "3" {
            return idx + 1;
        }
    }
    default_start
}

fn is_bpk_summary_row(row: &[Data]) -> bool {
    for c in row.iter().take(15) {
        let s = cell_to_string(c).trim().to_lowercase();
        if s == "jumlah"
            || s.starts_with("realisasi perjalanan dinas")
            || s == "selisih"
        {
            return true;
        }
    }
    false
}

struct PreparedBpkParticipant {
    row_number: usize,
    sheet_label: String,
    emp_key: String,
    existing_emp_id: Option<i64>,
    name_no_title: String,
    nip: Option<String>,
    position: String,
    grade: String,
    department_name: Option<String>,
    detail: TripParticipantDetailInput,
}

struct PreparedBpkTrip {
    assignment_number: String,
    assignment_date: String,
    trip_type: String,
    destination: String,
    destination_institution: String,
    purpose: String,
    departure_date: String,
    return_date: String,
    duration_days: i64,
    participants: Vec<PreparedBpkParticipant>,
}

fn parse_and_validate_bpk(
    conn: &Connection,
    file_path: &str,
) -> AppResult<(
    Vec<ImportRowError>,
    Vec<ImportPreviewItem>,
    Vec<PreparedBpkTrip>,
    usize,
)> {
    let mut workbook = open_workbook_auto(file_path)
        .map_err(|e| AppError::Excel(format!("Gagal membuka file Excel: {}", e)))?;
    let sheet_names = workbook.sheet_names().to_vec();

    let sheet_8a = sheet_names
        .iter()
        .find(|s| s.trim().eq_ignore_ascii_case("LAMPIRAN 8a"))
        .cloned();
    let sheet_8b = sheet_names
        .iter()
        .find(|s| s.trim().eq_ignore_ascii_case("Lampiran 8b"))
        .cloned();

    if sheet_8a.is_none() && sheet_8b.is_none() {
        return Err(AppError::Excel(
            "File Excel tidak memiliki sheet 'LAMPIRAN 8a' atau 'Lampiran 8b'".to_string(),
        ));
    }

    let employees = load_employee_lookups(conn)?;
    let mut emp_extra: HashMap<i64, String> = HashMap::new();
    {
        let mut stmt = conn.prepare("SELECT id, name_no_title FROM employees")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for r in rows {
            let (id, nnt) = r?;
            emp_extra.insert(id, nnt);
        }
    }

    let mut by_nip_norm: HashMap<String, i64> = HashMap::new();
    let mut by_name_norm: HashMap<String, i64> = HashMap::new();
    let mut emp_name_map: HashMap<i64, String> = HashMap::new();
    for e in &employees {
        emp_name_map.insert(e.id, e.name.clone());
        if let Some(ref nip) = e.nip {
            let norm = nip.replace(' ', "").trim().to_string();
            if !norm.is_empty() {
                by_nip_norm.insert(norm, e.id);
            }
        }
        by_name_norm.insert(e.name.trim().to_lowercase(), e.id);
        if let Some(nnt) = emp_extra.get(&e.id) {
            let nnt_trim = nnt.trim().to_lowercase();
            if !nnt_trim.is_empty() {
                by_name_norm.entry(nnt_trim).or_insert(e.id);
            }
        }
    }

    let mut existing_trip_numbers: HashSet<String> = HashSet::new();
    {
        let mut stmt = conn.prepare("SELECT LOWER(TRIM(assignment_number)) FROM official_trips")?;
        let db_nums = stmt.query_map([], |r| r.get::<_, String>(0))?;
        for n in db_nums {
            existing_trip_numbers.insert(n?);
        }
    }

    let mut errors = Vec::new();
    let mut preview_items = Vec::new();
    let mut grouped_map: BTreeMap<String, PreparedBpkTrip> = BTreeMap::new();
    let mut total_rows = 0usize;

    // Parse Sheet 8a (Luar Daerah)
    if let Some(ref s8a) = sheet_8a {
        let range = workbook
            .worksheet_range(s8a)
            .map_err(|e| AppError::Excel(format!("Gagal membaca sheet '{}': {}", s8a, e)))?;
        let all_rows: Vec<&[Data]> = range.rows().collect();
        let start_idx = find_bpk_data_start(&all_rows, 8);

        for (offset, row) in all_rows.iter().enumerate().skip(start_idx) {
            if is_bpk_summary_row(row) {
                break;
            }
            let excel_row = offset + 1;
            let name_no_title = bpk_clean_str(row.get(1));
            let nip_str = bpk_clean_str(row.get(2));
            let position = bpk_clean_str(row.get(3));
            let grade = bpk_clean_str(row.get(4));
            let purpose = bpk_clean_str(row.get(5));
            let dept_name = bpk_clean_str(row.get(6));
            let sppd_number = bpk_clean_str(row.get(7));
            let destination = bpk_clean_str(row.get(9));
            let destination_institution = bpk_clean_str(row.get(10));

            if name_no_title.is_empty() && purpose.is_empty() && sppd_number.is_empty() {
                continue;
            }
            total_rows += 1;

            let mut row_err = false;
            if name_no_title.is_empty() {
                errors.push(ImportRowError {
                    row_number: excel_row,
                    field: "8a: Nama Lengkap Tanpa Gelar".to_string(),
                    message: "Nama peserta wajib diisi".to_string(),
                });
                row_err = true;
            }
            if purpose.is_empty() {
                errors.push(ImportRowError {
                    row_number: excel_row,
                    field: "8a: Dalam Rangka".to_string(),
                    message: "Uraian kegiatan/keperluan wajib diisi".to_string(),
                });
                row_err = true;
            }
            if destination.is_empty() {
                errors.push(ImportRowError {
                    row_number: excel_row,
                    field: "8a: Daerah Tujuan".to_string(),
                    message: "Daerah tujuan wajib diisi".to_string(),
                });
                row_err = true;
            }

            let dep_date = match bpk_parse_date(row.get(11), true, "8a: Tanggal Brgkt") {
                Ok(d) => d,
                Err(msg) => {
                    errors.push(ImportRowError {
                        row_number: excel_row,
                        field: "8a: Brgkt".to_string(),
                        message: msg,
                    });
                    row_err = true;
                    String::new()
                }
            };
            let ret_date = match bpk_parse_date(row.get(12), true, "8a: Tanggal Kmbli") {
                Ok(d) => d,
                Err(msg) => {
                    errors.push(ImportRowError {
                        row_number: excel_row,
                        field: "8a: Kmbli".to_string(),
                        message: msg,
                    });
                    row_err = true;
                    String::new()
                }
            };
            let sppd_date_parsed =
                bpk_parse_date(row.get(8), false, "8a: Tanggal SPPD").unwrap_or_default();
            let sppd_date = if sppd_date_parsed.is_empty() {
                dep_date.clone()
            } else {
                sppd_date_parsed
            };

            let mut duration_days = 0i64;
            if !dep_date.is_empty() && !ret_date.is_empty() {
                if let (Ok(d1), Ok(d2)) = (
                    chrono::NaiveDate::parse_from_str(&dep_date, "%Y-%m-%d"),
                    chrono::NaiveDate::parse_from_str(&ret_date, "%Y-%m-%d"),
                ) {
                    match calculate_inclusive_days(d1, d2) {
                        Ok(days) => duration_days = days,
                        Err(e) => {
                            errors.push(ImportRowError {
                                row_number: excel_row,
                                field: "8a: Tanggal Kembali".to_string(),
                                message: e.to_string(),
                            });
                            row_err = true;
                        }
                    }
                }
            }

            let assign_no = if sppd_number.is_empty() {
                format!("BPK-8A-ROW-{}", excel_row)
            } else {
                sppd_number.clone()
            };
            if existing_trip_numbers.contains(&assign_no.to_lowercase()) {
                errors.push(ImportRowError {
                    row_number: excel_row,
                    field: "8a: No. SPPD".to_string(),
                    message: format!("Nomor SPPD/ST '{}' sudah ada di database", assign_no),
                });
                row_err = true;
            }

            let nip_norm = nip_str.replace(' ', "").trim().to_string();
            let existing_emp_id = if !nip_norm.is_empty() {
                by_nip_norm
                    .get(&nip_norm)
                    .copied()
                    .or_else(|| by_name_norm.get(&name_no_title.to_lowercase()).copied())
            } else {
                by_name_norm.get(&name_no_title.to_lowercase()).copied()
            };

            let emp_key = if let Some(eid) = existing_emp_id {
                format!("db:{}", eid)
            } else if !nip_norm.is_empty() {
                format!("new_nip:{}", nip_norm)
            } else {
                format!("new_name:{}", name_no_title.to_lowercase())
            };

            let emp_status_tag = if existing_emp_id.is_some() {
                "Pegawai Terdaftar"
            } else {
                "Pegawai Baru (Otomatis)"
            };

            preview_items.push(ImportPreviewItem {
                row_number: excel_row,
                summary: format!(
                    "[8a Luar Daerah] {} | {} ({}) -> {} ({} s.d. {})",
                    assign_no,
                    name_no_title,
                    emp_status_tag,
                    destination,
                    format_dd_mm_yyyy(&dep_date),
                    format_dd_mm_yyyy(&ret_date)
                ),
                status: if row_err { "error" } else { "valid" }.to_string(),
            });

            if row_err {
                continue;
            }

            let detail = TripParticipantDetailInput {
                employee_id: existing_emp_id.unwrap_or(0),
                sppd_number: assign_no.clone(),
                sppd_date: sppd_date.clone(),
                tbk_number: bpk_clean_str(row.get(14)),
                tbk_date: bpk_parse_date(row.get(15), false, "8a: Tanggal Bukti").unwrap_or_default(),
                daily_allowance_per_day: 0,
                daily_allowance: bpk_parse_money(row.get(17)),
                ticket_transport_cost: bpk_parse_money(row.get(18)),
                taxi_cost: bpk_parse_money(row.get(19)),
                lodging_cost: bpk_parse_money(row.get(20)),
                representation_cost: bpk_parse_money(row.get(21)),
                vehicle_rental_cost: bpk_parse_money(row.get(22)),
                other_cost: 0,
                hotel_name: bpk_clean_str(row.get(23)),
                hotel_bill_number: bpk_clean_str(row.get(24)),
                hotel_room_number: bpk_clean_str(row.get(25)),
                hotel_checkin_date: bpk_parse_date(row.get(26), false, "8a: Check In").unwrap_or_default(),
                hotel_checkout_date: bpk_parse_date(row.get(27), false, "8a: Check Out").unwrap_or_default(),
                dep_carrier: bpk_clean_str(row.get(28)),
                dep_ticket_number: bpk_clean_str(row.get(29)),
                dep_flight_number: bpk_clean_str(row.get(30)),
                dep_time: bpk_clean_str(row.get(31)),
                dep_seat_number: bpk_clean_str(row.get(32)),
                dep_date: bpk_parse_date(row.get(33), false, "8a: Tgl Brgkt Tiket").unwrap_or_default(),
                dep_origin: bpk_clean_str(row.get(34)),
                dep_destination: bpk_clean_str(row.get(35)),
                dep_price: bpk_parse_money(row.get(36)),
                ret_carrier: bpk_clean_str(row.get(37)),
                ret_ticket_number: bpk_clean_str(row.get(38)),
                ret_flight_number: bpk_clean_str(row.get(39)),
                ret_time: bpk_clean_str(row.get(40)),
                ret_seat_number: bpk_clean_str(row.get(41)),
                ret_date: bpk_parse_date(row.get(42), false, "8a: Tgl Kmbli Tiket").unwrap_or_default(),
                ret_origin: bpk_clean_str(row.get(43)),
                ret_destination: bpk_clean_str(row.get(44)),
                ret_price: bpk_parse_money(row.get(45)),
            };

            let participant = PreparedBpkParticipant {
                row_number: excel_row,
                sheet_label: "LAMPIRAN 8a".to_string(),
                emp_key,
                existing_emp_id,
                name_no_title,
                nip: if nip_str.is_empty() { None } else { Some(nip_str) },
                position,
                grade,
                department_name: if dept_name.is_empty() { None } else { Some(dept_name) },
                detail,
            };

            let group_key = format!("luar_daerah::{}", assign_no.to_lowercase());
            if let Some(existing) = grouped_map.get_mut(&group_key) {
                if existing.departure_date != dep_date || existing.return_date != ret_date {
                    errors.push(ImportRowError {
                        row_number: excel_row,
                        field: "8a: No. SPPD".to_string(),
                        message: format!(
                            "No. SPPD '{}' muncul lagi dengan tanggal berangkat/kembali berbeda",
                            assign_no
                        ),
                    });
                } else {
                    existing.participants.push(participant);
                }
            } else {
                grouped_map.insert(
                    group_key,
                    PreparedBpkTrip {
                        assignment_number: assign_no,
                        assignment_date: sppd_date,
                        trip_type: "luar_daerah".to_string(),
                        destination,
                        destination_institution,
                        purpose,
                        departure_date: dep_date,
                        return_date: ret_date,
                        duration_days,
                        participants: vec![participant],
                    },
                );
            }
        }
    }

    // Parse Sheet 8b (Dalam Daerah)
    if let Some(ref s8b) = sheet_8b {
        let range = workbook
            .worksheet_range(s8b)
            .map_err(|e| AppError::Excel(format!("Gagal membaca sheet '{}': {}", s8b, e)))?;
        let all_rows: Vec<&[Data]> = range.rows().collect();
        let start_idx = find_bpk_data_start(&all_rows, 10);

        for (offset, row) in all_rows.iter().enumerate().skip(start_idx) {
            if is_bpk_summary_row(row) {
                break;
            }
            let excel_row = offset + 1;
            let name_no_title = bpk_clean_str(row.get(1));
            let nip_str = bpk_clean_str(row.get(2));
            let position = bpk_clean_str(row.get(3));
            let grade = bpk_clean_str(row.get(4));
            let purpose = bpk_clean_str(row.get(5));
            let sppd_number = bpk_clean_str(row.get(6));
            let destination = bpk_clean_str(row.get(8));

            if name_no_title.is_empty() && purpose.is_empty() && sppd_number.is_empty() {
                continue;
            }
            total_rows += 1;

            let mut row_err = false;
            if name_no_title.is_empty() {
                errors.push(ImportRowError {
                    row_number: excel_row,
                    field: "8b: Nama Lengkap Tanpa Gelar".to_string(),
                    message: "Nama peserta wajib diisi".to_string(),
                });
                row_err = true;
            }
            if purpose.is_empty() {
                errors.push(ImportRowError {
                    row_number: excel_row,
                    field: "8b: Keperluan / Dalam Rangka".to_string(),
                    message: "Keperluan perjalanan wajib diisi".to_string(),
                });
                row_err = true;
            }
            if destination.is_empty() {
                errors.push(ImportRowError {
                    row_number: excel_row,
                    field: "8b: Tempat Tujuan".to_string(),
                    message: "Tempat tujuan wajib diisi".to_string(),
                });
                row_err = true;
            }

            let dep_date = match bpk_parse_date(row.get(9), true, "8b: Tanggal Berangkat") {
                Ok(d) => d,
                Err(msg) => {
                    errors.push(ImportRowError {
                        row_number: excel_row,
                        field: "8b: Berangkat".to_string(),
                        message: msg,
                    });
                    row_err = true;
                    String::new()
                }
            };
            let ret_date = match bpk_parse_date(row.get(10), true, "8b: Tanggal Kembali") {
                Ok(d) => d,
                Err(msg) => {
                    errors.push(ImportRowError {
                        row_number: excel_row,
                        field: "8b: Kembali".to_string(),
                        message: msg,
                    });
                    row_err = true;
                    String::new()
                }
            };
            let sppd_date_parsed =
                bpk_parse_date(row.get(7), false, "8b: Tanggal SPPD").unwrap_or_default();
            let sppd_date = if sppd_date_parsed.is_empty() {
                dep_date.clone()
            } else {
                sppd_date_parsed
            };

            let mut duration_days = 0i64;
            if !dep_date.is_empty() && !ret_date.is_empty() {
                if let (Ok(d1), Ok(d2)) = (
                    chrono::NaiveDate::parse_from_str(&dep_date, "%Y-%m-%d"),
                    chrono::NaiveDate::parse_from_str(&ret_date, "%Y-%m-%d"),
                ) {
                    match calculate_inclusive_days(d1, d2) {
                        Ok(days) => duration_days = days,
                        Err(e) => {
                            errors.push(ImportRowError {
                                row_number: excel_row,
                                field: "8b: Tanggal Kembali".to_string(),
                                message: e.to_string(),
                            });
                            row_err = true;
                        }
                    }
                }
            }

            let assign_no = if sppd_number.is_empty() {
                format!("BPK-8B-ROW-{}", excel_row)
            } else {
                sppd_number.clone()
            };
            if existing_trip_numbers.contains(&assign_no.to_lowercase()) {
                errors.push(ImportRowError {
                    row_number: excel_row,
                    field: "8b: No. SPPD".to_string(),
                    message: format!("Nomor SPPD/ST '{}' sudah ada di database", assign_no),
                });
                row_err = true;
            }

            let nip_norm = nip_str.replace(' ', "").trim().to_string();
            let existing_emp_id = if !nip_norm.is_empty() {
                by_nip_norm
                    .get(&nip_norm)
                    .copied()
                    .or_else(|| by_name_norm.get(&name_no_title.to_lowercase()).copied())
            } else {
                by_name_norm.get(&name_no_title.to_lowercase()).copied()
            };

            let emp_key = if let Some(eid) = existing_emp_id {
                format!("db:{}", eid)
            } else if !nip_norm.is_empty() {
                format!("new_nip:{}", nip_norm)
            } else {
                format!("new_name:{}", name_no_title.to_lowercase())
            };

            let emp_status_tag = if existing_emp_id.is_some() {
                "Pegawai Terdaftar"
            } else {
                "Pegawai Baru (Otomatis)"
            };

            preview_items.push(ImportPreviewItem {
                row_number: excel_row,
                summary: format!(
                    "[8b Dalam Daerah] {} | {} ({}) -> {} ({} s.d. {})",
                    assign_no,
                    name_no_title,
                    emp_status_tag,
                    destination,
                    format_dd_mm_yyyy(&dep_date),
                    format_dd_mm_yyyy(&ret_date)
                ),
                status: if row_err { "error" } else { "valid" }.to_string(),
            });

            if row_err {
                continue;
            }

            let per_day = bpk_parse_money(row.get(15));
            let total_daily_raw = bpk_parse_money(row.get(16));
            let daily_allowance = if total_daily_raw > 0 {
                total_daily_raw
            } else {
                per_day * duration_days.max(1)
            };

            let detail = TripParticipantDetailInput {
                employee_id: existing_emp_id.unwrap_or(0),
                sppd_number: assign_no.clone(),
                sppd_date: sppd_date.clone(),
                tbk_number: bpk_clean_str(row.get(12)),
                tbk_date: bpk_parse_date(row.get(13), false, "8b: Tanggal Bukti").unwrap_or_default(),
                daily_allowance_per_day: per_day,
                daily_allowance,
                ticket_transport_cost: bpk_parse_money(row.get(17)),
                other_cost: bpk_parse_money(row.get(18)),
                ..Default::default()
            };

            let participant = PreparedBpkParticipant {
                row_number: excel_row,
                sheet_label: "Lampiran 8b".to_string(),
                emp_key,
                existing_emp_id,
                name_no_title,
                nip: if nip_str.is_empty() { None } else { Some(nip_str) },
                position,
                grade,
                department_name: None,
                detail,
            };

            let group_key = format!("dalam_daerah::{}", assign_no.to_lowercase());
            if let Some(existing) = grouped_map.get_mut(&group_key) {
                if existing.departure_date != dep_date || existing.return_date != ret_date {
                    errors.push(ImportRowError {
                        row_number: excel_row,
                        field: "8b: No. SPPD".to_string(),
                        message: format!(
                            "No. SPPD '{}' muncul lagi dengan tanggal berangkat/kembali berbeda",
                            assign_no
                        ),
                    });
                } else {
                    existing.participants.push(participant);
                }
            } else {
                grouped_map.insert(
                    group_key,
                    PreparedBpkTrip {
                        assignment_number: assign_no,
                        assignment_date: sppd_date,
                        trip_type: "dalam_daerah".to_string(),
                        destination,
                        destination_institution: String::new(),
                        purpose,
                        departure_date: dep_date,
                        return_date: ret_date,
                        duration_days,
                        participants: vec![participant],
                    },
                );
            }
        }
    }

    let grouped: Vec<PreparedBpkTrip> = grouped_map.into_values().collect();

    // Check employee overlaps against DB and within this batch
    let mut db_stmt = conn.prepare(
        "SELECT ot.assignment_number, ot.departure_date, ot.return_date
         FROM trip_participants tp
         JOIN official_trips ot ON ot.id = tp.official_trip_id
         WHERE tp.employee_id = ?1 AND ot.deleted_at IS NULL
           AND ot.departure_date <= ?3 AND ot.return_date >= ?2",
    )?;
    let mut batch_ranges: HashMap<String, Vec<(String, String, String)>> = HashMap::new();

    for trip in &grouped {
        for p in &trip.participants {
            if let Some(eid) = p.existing_emp_id {
                let conflicts: Vec<(String, String, String)> = db_stmt
                    .query_map(params![eid, trip.departure_date, trip.return_date], |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                    })?
                    .filter_map(Result::ok)
                    .collect();
                for (c_no, c_dep, c_ret) in conflicts {
                    errors.push(ImportRowError {
                        row_number: p.row_number,
                        field: format!("{}: Jadwal Tumpang Tindih", p.sheet_label),
                        message: format!(
                            "{} pada SPPD '{}' ({} s.d. {}) bentrok dengan ST '{}' ({} s.d. {}) di database",
                            p.name_no_title,
                            trip.assignment_number,
                            format_dd_mm_yyyy(&trip.departure_date),
                            format_dd_mm_yyyy(&trip.return_date),
                            c_no,
                            format_dd_mm_yyyy(&c_dep),
                            format_dd_mm_yyyy(&c_ret)
                        ),
                    });
                }
            }
            let entry = batch_ranges.entry(p.emp_key.clone()).or_default();
            for (prev_no, prev_dep, prev_ret) in entry.iter() {
                if *prev_dep <= trip.return_date && *prev_ret >= trip.departure_date {
                    errors.push(ImportRowError {
                        row_number: p.row_number,
                        field: format!("{}: Jadwal Tumpang Tindih", p.sheet_label),
                        message: format!(
                            "{} memiliki tanggal bentrok antara '{}' ({} s.d. {}) dan '{}' ({} s.d. {})",
                            p.name_no_title,
                            prev_no,
                            format_dd_mm_yyyy(prev_dep),
                            format_dd_mm_yyyy(prev_ret),
                            trip.assignment_number,
                            format_dd_mm_yyyy(&trip.departure_date),
                            format_dd_mm_yyyy(&trip.return_date)
                        ),
                    });
                }
            }
            entry.push((
                trip.assignment_number.clone(),
                trip.departure_date.clone(),
                trip.return_date.clone(),
            ));
        }
    }

    Ok((errors, preview_items, grouped, total_rows))
}

fn preview_bpk_import(conn: &Connection, file_path: &str) -> AppResult<ImportPreviewResult> {
    let (errors, preview_items, grouped, total_rows) = parse_and_validate_bpk(conn, file_path)?;
    let error_count = errors.len();
    let invalid_rows: HashSet<usize> = errors.iter().map(|e| e.row_number).collect();
    let valid_count = total_rows.saturating_sub(invalid_rows.len());

    Ok(ImportPreviewResult {
        mode: "bpk_lampiran".to_string(),
        total_rows,
        valid_count,
        error_count,
        ambiguous_count: 0,
        preview_items,
        errors,
        ambiguous_matches: Vec::new(),
        grouped_trip_count: grouped.len(),
    })
}

fn commit_bpk_import(
    conn: &mut Connection,
    file_path: &str,
    user_id: Option<i64>,
    imports_dir: &Path,
) -> AppResult<ImportCommitResult> {
    let (errors, _, grouped, _) = parse_and_validate_bpk(conn, file_path)?;
    if !errors.is_empty() {
        let err_path = write_error_report(&errors, imports_dir)?;
        return Err(AppError::Validation(format!(
            "Terdapat {} kesalahan validasi pada file Lampiran 8a/8b. Laporan error disimpan di: {}",
            errors.len(),
            err_path
        )));
    }
    if grouped.is_empty() {
        return Err(AppError::Validation(
            "Tidak ada baris data perjalanan pada sheet LAMPIRAN 8a / Lampiran 8b".to_string(),
        ));
    }

    let now = now_iso();
    let tx = conn.transaction()?;

    let mut dept_cache: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = tx.prepare("SELECT id, LOWER(TRIM(name)) FROM departments")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for r in rows {
            let (id, name) = r?;
            dept_cache.insert(name, id);
        }
    }

    let mut new_emp_cache: HashMap<String, i64> = HashMap::new();
    let mut imported_trips = 0usize;
    let mut participant_links = 0usize;

    for trip in grouped {
        tx.execute(
            "INSERT INTO official_trips (
                assignment_number, assignment_date, trip_type, destination, destination_institution, purpose,
                departure_date, return_date, duration_days, notes, created_by, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'Impor Lampiran 8a/8b', ?10, ?11, ?11)",
            params![
                trip.assignment_number,
                trip.assignment_date,
                trip.trip_type,
                trip.destination,
                trip.destination_institution,
                trip.purpose,
                trip.departure_date,
                trip.return_date,
                trip.duration_days,
                user_id,
                now
            ],
        )?;
        let trip_id = tx.last_insert_rowid();

        let mut seen_emp_in_trip = HashSet::new();
        for p in trip.participants {
            let dept_id = if let Some(ref dname) = p.department_name {
                let dkey = dname.trim().to_lowercase();
                if let Some(&id) = dept_cache.get(&dkey) {
                    Some(id)
                } else {
                    tx.execute(
                        "INSERT INTO departments (name, description, is_active, created_at, updated_at)
                         VALUES (?1, '', 1, ?2, ?2)",
                        params![dname.trim(), now],
                    )?;
                    let id = tx.last_insert_rowid();
                    dept_cache.insert(dkey, id);
                    Some(id)
                }
            } else {
                None
            };

            let emp_id = if let Some(eid) = p.existing_emp_id {
                eid
            } else if let Some(&cached_id) = new_emp_cache.get(&p.emp_key) {
                cached_id
            } else {
                tx.execute(
                    "INSERT INTO employees (nip, name, name_no_title, position, rank, grade, department_id, is_active, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, '', ?5, ?6, 1, ?7, ?7)",
                    params![
                        p.nip,
                        p.name_no_title,
                        p.name_no_title,
                        p.position,
                        p.grade,
                        dept_id,
                        now
                    ],
                )?;
                let eid = tx.last_insert_rowid();
                new_emp_cache.insert(p.emp_key.clone(), eid);
                eid
            };

            if !seen_emp_in_trip.insert(emp_id) {
                continue;
            }

            let d = &p.detail;
            let (daily_allowance, total_paid) = if trip.trip_type == "dalam_daerah" {
                let da = if d.daily_allowance > 0 {
                    d.daily_allowance
                } else {
                    d.daily_allowance_per_day * trip.duration_days
                };
                let total = da + d.ticket_transport_cost + d.other_cost;
                (da, total)
            } else {
                let total = d.daily_allowance
                    + d.ticket_transport_cost
                    + d.taxi_cost
                    + d.lodging_cost
                    + d.representation_cost
                    + d.vehicle_rental_cost;
                (d.daily_allowance, total)
            };

            tx.execute(
                "INSERT INTO trip_participants (
                    official_trip_id, employee_id, created_at,
                    sppd_number, sppd_date, tbk_number, tbk_date,
                    daily_allowance_per_day, daily_allowance, ticket_transport_cost,
                    taxi_cost, lodging_cost, representation_cost, vehicle_rental_cost,
                    other_cost, total_paid,
                    hotel_name, hotel_bill_number, hotel_room_number, hotel_checkin_date, hotel_checkout_date,
                    dep_carrier, dep_ticket_number, dep_flight_number, dep_time, dep_seat_number,
                    dep_date, dep_origin, dep_destination, dep_price,
                    ret_carrier, ret_ticket_number, ret_flight_number, ret_time, ret_seat_number,
                    ret_date, ret_origin, ret_destination, ret_price
                ) VALUES (
                    ?1, ?2, ?3,
                    ?4, ?5, ?6, ?7,
                    ?8, ?9, ?10,
                    ?11, ?12, ?13, ?14,
                    ?15, ?16,
                    ?17, ?18, ?19, ?20, ?21,
                    ?22, ?23, ?24, ?25, ?26,
                    ?27, ?28, ?29, ?30,
                    ?31, ?32, ?33, ?34, ?35,
                    ?36, ?37, ?38, ?39
                )",
                params![
                    trip_id,
                    emp_id,
                    now,
                    d.sppd_number.trim(),
                    d.sppd_date.trim(),
                    d.tbk_number.trim(),
                    d.tbk_date.trim(),
                    d.daily_allowance_per_day,
                    daily_allowance,
                    d.ticket_transport_cost,
                    d.taxi_cost,
                    d.lodging_cost,
                    d.representation_cost,
                    d.vehicle_rental_cost,
                    d.other_cost,
                    total_paid,
                    d.hotel_name.trim(),
                    d.hotel_bill_number.trim(),
                    d.hotel_room_number.trim(),
                    d.hotel_checkin_date.trim(),
                    d.hotel_checkout_date.trim(),
                    d.dep_carrier.trim(),
                    d.dep_ticket_number.trim(),
                    d.dep_flight_number.trim(),
                    d.dep_time.trim(),
                    d.dep_seat_number.trim(),
                    d.dep_date.trim(),
                    d.dep_origin.trim(),
                    d.dep_destination.trim(),
                    d.dep_price,
                    d.ret_carrier.trim(),
                    d.ret_ticket_number.trim(),
                    d.ret_flight_number.trim(),
                    d.ret_time.trim(),
                    d.ret_seat_number.trim(),
                    d.ret_date.trim(),
                    d.ret_origin.trim(),
                    d.ret_destination.trim(),
                    d.ret_price
                ],
            )?;
            participant_links += 1;
        }
        imported_trips += 1;
    }

    log_activity(
        &tx,
        user_id,
        "IMPORT_BPK_LAMPIRAN",
        "official_trips",
        None,
        &format!(
            "Mengimpor {} perjalanan ({} baris peserta) dari Rekap Lampiran 8a & 8b",
            imported_trips, participant_links
        ),
    )?;
    tx.commit()?;

    Ok(ImportCommitResult {
        mode: "bpk_lampiran".to_string(),
        imported_count: imported_trips,
        participant_links_created: participant_links,
        error_report_path: None,
    })
}
