use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use calamine::{open_workbook_auto, Data, Reader};
use rusqlite::{params, Connection};
use rust_xlsxwriter::{Format, Workbook};

use crate::error::{AppError, AppResult};
use crate::models::import::{
    AmbiguousCandidate, AmbiguousEmployeeMatch, ExcelSheetPreview, ExcelWorkbookInfo,
    ImportColumnMapping, ImportCommitResult, ImportPreviewItem, ImportPreviewResult,
    ImportRowError,
};
use crate::repositories::activity_repo::log_activity;
use crate::utils::date::{calculate_inclusive_days, now_iso, parse_flexible_date};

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
