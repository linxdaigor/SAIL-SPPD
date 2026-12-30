use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{AppError, AppResult};
use crate::models::evidence::{EvidencePdfPayload, TripEvidenceItem, UploadEvidenceInput};
use crate::repositories::activity_repo::log_activity;
use crate::utils::date::now_iso;
use crate::utils::encode_base64;

pub const MAX_EVIDENCE_BYTES: u64 = 10 * 1024 * 1024; // 10 MB

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "evidence.pdf".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn validate_pdf_source(source_path: &Path) -> AppResult<(u64, String)> {
    if !source_path.exists() || !source_path.is_file() {
        return Err(AppError::NotFound(
            "File PDF bukti laporan tidak ditemukan".to_string(),
        ));
    }

    let ext = source_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    if ext != "pdf" {
        return Err(AppError::Validation(
            "Bukti laporan perjalanan dinas harus berupa file PDF (.pdf)".to_string(),
        ));
    }

    let meta = std::fs::metadata(source_path)?;
    let size = meta.len();
    if size == 0 {
        return Err(AppError::Validation("File PDF tidak boleh kosong".to_string()));
    }
    if size > MAX_EVIDENCE_BYTES {
        let mb = (size as f64) / (1024.0 * 1024.0);
        return Err(AppError::Validation(format!(
            "Ukuran file PDF ({:.2} MB) melebihi batas maksimal 10 MB",
            mb
        )));
    }

    let mut f = std::fs::File::open(source_path)?;
    let mut magic = [0u8; 5];
    let n = f.read(&mut magic)?;
    if n < 5 || &magic != b"%PDF-" {
        return Err(AppError::Validation(
            "File yang dipilih bukan dokumen PDF yang valid (header %PDF- tidak ditemukan)".to_string(),
        ));
    }

    let orig_name = source_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "evidence.pdf".to_string());
    Ok((size, orig_name))
}

pub fn list_evidences(
    conn: &Connection,
    search: Option<&str>,
    trip_id: Option<i64>,
) -> AppResult<Vec<TripEvidenceItem>> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    let mut stmt = conn.prepare(
        "SELECT ev.id, ev.official_trip_id, ot.assignment_number, ot.destination,
                ot.departure_date, ot.return_date, ev.title, ev.original_file_name,
                ev.file_size_bytes, ev.notes, u.full_name, ev.created_at
         FROM trip_evidences ev
         LEFT JOIN official_trips ot ON ot.id = ev.official_trip_id
         LEFT JOIN users u ON u.id = ev.uploaded_by
         WHERE (?1 IS NULL OR ev.official_trip_id = ?1)
           AND (?2 IS NULL
                OR LOWER(ev.title) LIKE ?2
                OR LOWER(ev.original_file_name) LIKE ?2
                OR LOWER(ev.notes) LIKE ?2
                OR LOWER(COALESCE(ot.assignment_number, '')) LIKE ?2
                OR LOWER(COALESCE(ot.destination, '')) LIKE ?2)
         ORDER BY ev.created_at DESC, ev.id DESC",
    )?;

    let rows = stmt.query_map(params![trip_id, search_pattern], |r| {
        Ok(TripEvidenceItem {
            id: r.get(0)?,
            official_trip_id: r.get(1)?,
            assignment_number: r.get(2)?,
            destination: r.get(3)?,
            departure_date: r.get(4)?,
            return_date: r.get(5)?,
            title: r.get(6)?,
            original_file_name: r.get(7)?,
            file_size_bytes: r.get::<_, i64>(8)? as u64,
            notes: r.get(9)?,
            uploaded_by_name: r.get(10)?,
            created_at: r.get(11)?,
        })
    })?;

    let mut list = Vec::new();
    for row in rows {
        list.push(row?);
    }
    Ok(list)
}

pub fn get_evidence_by_id(conn: &Connection, id: i64) -> AppResult<TripEvidenceItem> {
    conn.query_row(
        "SELECT ev.id, ev.official_trip_id, ot.assignment_number, ot.destination,
                ot.departure_date, ot.return_date, ev.title, ev.original_file_name,
                ev.file_size_bytes, ev.notes, u.full_name, ev.created_at
         FROM trip_evidences ev
         LEFT JOIN official_trips ot ON ot.id = ev.official_trip_id
         LEFT JOIN users u ON u.id = ev.uploaded_by
         WHERE ev.id = ?1",
        params![id],
        |r| {
            Ok(TripEvidenceItem {
                id: r.get(0)?,
                official_trip_id: r.get(1)?,
                assignment_number: r.get(2)?,
                destination: r.get(3)?,
                departure_date: r.get(4)?,
                return_date: r.get(5)?,
                title: r.get(6)?,
                original_file_name: r.get(7)?,
                file_size_bytes: r.get::<_, i64>(8)? as u64,
                notes: r.get(9)?,
                uploaded_by_name: r.get(10)?,
                created_at: r.get(11)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound("Bukti laporan PDF tidak ditemukan".to_string()))
}

pub fn upload_evidence(
    conn: &Connection,
    evidences_dir: &Path,
    input: &UploadEvidenceInput,
    user_id: Option<i64>,
) -> AppResult<TripEvidenceItem> {
    let source = Path::new(input.source_path.trim());
    let (file_size, original_file_name) = validate_pdf_source(source)?;

    if let Some(tid) = input.official_trip_id {
        let trip_ok: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM official_trips WHERE id = ?1 AND deleted_at IS NULL)",
            params![tid],
            |r| r.get(0),
        )?;
        if !trip_ok {
            return Err(AppError::NotFound(
                "Surat tugas yang dipilih tidak ditemukan atau sudah dihapus".to_string(),
            ));
        }
    }

    let title = if input.title.trim().is_empty() {
        source
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Bukti Laporan Perjalanan Dinas".to_string())
    } else {
        input.title.trim().to_string()
    };

    std::fs::create_dir_all(evidences_dir)?;
    let ts = chrono::Local::now().format("%Y%m%d_%H%M%S_%3f");
    let clean_orig = sanitize_filename(&original_file_name);
    let stored_file_name = format!("ev_{}_{}", ts, clean_orig);
    let dest_path = evidences_dir.join(&stored_file_name);
    std::fs::copy(source, &dest_path)?;

    let now = now_iso();
    let dest_str = dest_path.to_string_lossy().to_string();

    let res = conn.execute(
        "INSERT INTO trip_evidences (
            official_trip_id, title, original_file_name, stored_file_name,
            file_path, file_size_bytes, notes, uploaded_by, created_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            input.official_trip_id,
            title,
            original_file_name,
            stored_file_name,
            dest_str,
            file_size as i64,
            input.notes.trim(),
            user_id,
            now
        ],
    );
    if let Err(e) = res {
        let _ = std::fs::remove_file(&dest_path);
        return Err(AppError::Database(e));
    }

    let id = conn.last_insert_rowid();
    log_activity(
        conn,
        user_id,
        "UPLOAD_EVIDENCE",
        "trip_evidences",
        Some(id),
        &format!("Mengunggah bukti PDF '{}' ({} byte)", title, file_size),
    )?;

    get_evidence_by_id(conn, id)
}

fn get_stored_file_path(conn: &Connection, id: i64) -> AppResult<(String, String, PathBuf, u64)> {
    let row: Option<(String, String, String, i64)> = conn
        .query_row(
            "SELECT title, original_file_name, file_path, file_size_bytes FROM trip_evidences WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((title, orig_name, path_str, size)) = row else {
        return Err(AppError::NotFound(
            "Bukti laporan PDF tidak ditemukan".to_string(),
        ));
    };
    Ok((title, orig_name, PathBuf::from(path_str), size as u64))
}

pub fn get_evidence_pdf_data(conn: &Connection, id: i64) -> AppResult<EvidencePdfPayload> {
    let (title, original_file_name, path, file_size_bytes) = get_stored_file_path(conn, id)?;
    if !path.exists() {
        return Err(AppError::NotFound(
            "File fisik PDF tidak ditemukan di folder aplikasi".to_string(),
        ));
    }
    let bytes = std::fs::read(&path)?;
    Ok(EvidencePdfPayload {
        id,
        title,
        original_file_name,
        file_size_bytes,
        data_base64: encode_base64(&bytes),
    })
}

pub fn export_evidence_copy(conn: &Connection, id: i64, dest_path: &str) -> AppResult<String> {
    let (_, _, path, _) = get_stored_file_path(conn, id)?;
    if !path.exists() {
        return Err(AppError::NotFound(
            "File fisik PDF tidak ditemukan di folder aplikasi".to_string(),
        ));
    }
    std::fs::copy(&path, dest_path)?;
    Ok(dest_path.to_string())
}

pub fn delete_evidence(conn: &Connection, id: i64, user_id: Option<i64>) -> AppResult<()> {
    let (title, _, path, _) = get_stored_file_path(conn, id)?;
    conn.execute("DELETE FROM trip_evidences WHERE id = ?1", params![id])?;
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    log_activity(
        conn,
        user_id,
        "DELETE_EVIDENCE",
        "trip_evidences",
        Some(id),
        &format!("Menghapus bukti PDF '{}'", title),
    )?;
    Ok(())
}
