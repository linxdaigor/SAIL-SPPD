use std::collections::{HashMap, HashSet};

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{AppError, AppResult};
use crate::models::trip::{
    CheckOverlapInput, OfficialTrip, OfficialTripDetail, SaveTripResult, TripFilter, TripInput,
    TripOverlapWarning, TripParticipantDetailInput, TripParticipantInfo,
};
use crate::utils::date::{
    calculate_inclusive_days, format_dd_mm_yyyy, now_iso, parse_iso_date,
};

fn validate_trip_input(input: &TripInput) -> AppResult<(String, String, i64)> {
    let assignment_number = input.assignment_number.trim();
    if assignment_number.is_empty() {
        return Err(AppError::Validation(
            "Nomor surat tugas wajib diisi".to_string(),
        ));
    }
    if input.destination.trim().is_empty() {
        return Err(AppError::Validation("Tujuan perjalanan wajib diisi".to_string()));
    }
    if input.purpose.trim().is_empty() {
        return Err(AppError::Validation(
            "Maksud/keperluan perjalanan wajib diisi".to_string(),
        ));
    }
    if input.trip_type != "dalam_daerah" && input.trip_type != "luar_daerah" {
        return Err(AppError::Validation(
            "Jenis perjalanan harus 'dalam_daerah' atau 'luar_daerah'".to_string(),
        ));
    }

    let assign_date = parse_iso_date(&input.assignment_date, "Tanggal surat tugas")?;
    let dep_date = parse_iso_date(&input.departure_date, "Tanggal berangkat")?;
    let ret_date = parse_iso_date(&input.return_date, "Tanggal kembali")?;
    let duration = calculate_inclusive_days(dep_date, ret_date)?;

    if input.participant_ids.is_empty() {
        return Err(AppError::Validation(
            "Setiap surat tugas wajib memiliki minimal satu peserta".to_string(),
        ));
    }

    let mut seen = HashSet::new();
    for &eid in &input.participant_ids {
        if !seen.insert(eid) {
            return Err(AppError::Validation(
                "Pegawai tidak boleh tercatat dua kali pada surat tugas yang sama".to_string(),
            ));
        }
    }

    let _ = assign_date;
    Ok((
        dep_date.format("%Y-%m-%d").to_string(),
        ret_date.format("%Y-%m-%d").to_string(),
        duration,
    ))
}

fn insert_participant_detail(
    tx: &rusqlite::Transaction<'_>,
    trip_id: i64,
    emp_id: i64,
    trip_type: &str,
    duration_days: i64,
    detail: Option<&TripParticipantDetailInput>,
    now: &str,
) -> AppResult<()> {
    let d = detail.cloned().unwrap_or(TripParticipantDetailInput {
        employee_id: emp_id,
        ..Default::default()
    });

    let (daily_allowance, total_paid) = if trip_type == "dalam_daerah" {
        let da = if d.daily_allowance_per_day > 0 {
            d.daily_allowance_per_day * duration_days
        } else {
            d.daily_allowance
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
    Ok(())
}

pub fn check_trip_overlaps(
    conn: &Connection,
    input: &CheckOverlapInput,
) -> AppResult<Vec<TripOverlapWarning>> {
    let dep = parse_iso_date(&input.departure_date, "Tanggal berangkat")?;
    let ret = parse_iso_date(&input.return_date, "Tanggal kembali")?;
    calculate_inclusive_days(dep, ret)?;

    let dep_s = dep.format("%Y-%m-%d").to_string();
    let ret_s = ret.format("%Y-%m-%d").to_string();

    let mut warnings = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT e.id, e.name, ot.id, ot.assignment_number, ot.destination, ot.departure_date, ot.return_date
         FROM trip_participants tp
         JOIN official_trips ot ON ot.id = tp.official_trip_id
         JOIN employees e ON e.id = tp.employee_id
         WHERE tp.employee_id = ?1
           AND ot.deleted_at IS NULL
           AND (?2 IS NULL OR ot.id != ?2)
           AND ot.departure_date <= ?4
           AND ot.return_date >= ?3
         ORDER BY ot.departure_date ASC",
    )?;

    for &emp_id in &input.participant_ids {
        let rows = stmt.query_map(
            params![emp_id, input.exclude_trip_id, dep_s, ret_s],
            |r| {
                Ok(TripOverlapWarning {
                    employee_id: r.get(0)?,
                    employee_name: r.get(1)?,
                    conflicting_trip_id: r.get(2)?,
                    conflicting_assignment_number: r.get(3)?,
                    conflicting_destination: r.get(4)?,
                    conflicting_departure_date: r.get(5)?,
                    conflicting_return_date: r.get(6)?,
                })
            },
        )?;
        for r in rows {
            warnings.push(r?);
        }
    }

    Ok(warnings)
}

pub fn list_trips(conn: &Connection, filter: &TripFilter) -> AppResult<Vec<OfficialTrip>> {
    let search = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let trip_type = filter
        .trip_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(|s| s.to_string());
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
    let include_deleted = filter.include_deleted.unwrap_or(false);

    let mut stmt = conn.prepare(
        "SELECT ot.id, ot.assignment_number, ot.assignment_date, ot.trip_type,
                ot.destination, ot.destination_institution, ot.purpose, ot.departure_date, ot.return_date,
                ot.duration_days, ot.notes, ot.deleted_at, ot.created_at, ot.updated_at,
                COALESCE((SELECT SUM(tp.total_paid) FROM trip_participants tp WHERE tp.official_trip_id = ot.id), 0) AS total_cost
         FROM official_trips ot
         WHERE (?1 = 1 OR ot.deleted_at IS NULL)
           AND (?2 IS NULL OR ot.trip_type = ?2)
           AND (?3 IS NULL OR strftime('%Y', ot.departure_date) = ?3)
           AND (?4 IS NULL OR ot.departure_date >= ?4)
           AND (?5 IS NULL OR ot.departure_date <= ?5)
           AND (?6 IS NULL OR EXISTS (
                SELECT 1 FROM trip_participants tp2 WHERE tp2.official_trip_id = ot.id AND tp2.employee_id = ?6
           ))
           AND (?7 IS NULL OR EXISTS (
                SELECT 1 FROM trip_participants tp3
                JOIN employees e3 ON e3.id = tp3.employee_id
                WHERE tp3.official_trip_id = ot.id AND e3.department_id = ?7
           ))
           AND (?8 IS NULL
                OR LOWER(ot.assignment_number) LIKE ?8
                OR LOWER(ot.destination) LIKE ?8
                OR LOWER(ot.destination_institution) LIKE ?8
                OR LOWER(ot.purpose) LIKE ?8
                OR EXISTS (
                    SELECT 1 FROM trip_participants tp4
                    JOIN employees e4 ON e4.id = tp4.employee_id
                    WHERE tp4.official_trip_id = ot.id AND LOWER(e4.name) LIKE ?8
                ))
         ORDER BY ot.departure_date DESC, ot.id DESC",
    )?;

    let rows = stmt.query_map(
        params![
            if include_deleted { 1 } else { 0 },
            trip_type,
            year_str,
            start_date,
            end_date,
            filter.employee_id,
            filter.department_id,
            search
        ],
        |r| {
            Ok(OfficialTrip {
                id: r.get(0)?,
                assignment_number: r.get(1)?,
                assignment_date: r.get(2)?,
                trip_type: r.get(3)?,
                destination: r.get(4)?,
                destination_institution: r.get(5)?,
                purpose: r.get(6)?,
                departure_date: r.get(7)?,
                return_date: r.get(8)?,
                duration_days: r.get(9)?,
                notes: r.get(10)?,
                participant_count: 0,
                participant_names: Vec::new(),
                total_cost: r.get(14)?,
                deleted_at: r.get(11)?,
                created_at: r.get(12)?,
                updated_at: r.get(13)?,
            })
        },
    )?;

    let mut trips = Vec::new();
    for r in rows {
        trips.push(r?);
    }

    if trips.is_empty() {
        return Ok(trips);
    }

    let mut map: HashMap<i64, Vec<String>> = HashMap::new();
    let mut p_stmt = conn.prepare(
        "SELECT tp.official_trip_id, e.name
         FROM trip_participants tp
         JOIN employees e ON e.id = tp.employee_id
         ORDER BY e.name ASC",
    )?;
    let p_rows = p_stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
    for r in p_rows {
        let (tid, ename) = r?;
        map.entry(tid).or_default().push(ename);
    }

    for trip in &mut trips {
        if let Some(names) = map.remove(&trip.id) {
            trip.participant_count = names.len() as i64;
            trip.participant_names = names;
        }
    }

    Ok(trips)
}

pub fn get_trip_detail(conn: &Connection, id: i64) -> AppResult<OfficialTripDetail> {
    let mut detail = conn
        .query_row(
            "SELECT id, assignment_number, assignment_date, trip_type, destination, destination_institution,
                    purpose, departure_date, return_date, duration_days, notes, deleted_at, created_at, updated_at
             FROM official_trips WHERE id = ?1",
            params![id],
            |r| {
                Ok(OfficialTripDetail {
                    id: r.get(0)?,
                    assignment_number: r.get(1)?,
                    assignment_date: r.get(2)?,
                    trip_type: r.get(3)?,
                    destination: r.get(4)?,
                    destination_institution: r.get(5)?,
                    purpose: r.get(6)?,
                    departure_date: r.get(7)?,
                    return_date: r.get(8)?,
                    duration_days: r.get(9)?,
                    notes: r.get(10)?,
                    participants: Vec::new(),
                    deleted_at: r.get(11)?,
                    created_at: r.get(12)?,
                    updated_at: r.get(13)?,
                })
            },
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound("Surat tugas tidak ditemukan".to_string()))?;

    let mut stmt = conn.prepare(
        "SELECT e.id, e.nip, e.name, e.name_no_title, e.position, e.grade, d.name, e.is_active,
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
         JOIN employees e ON e.id = tp.employee_id
         LEFT JOIN departments d ON d.id = e.department_id
         WHERE tp.official_trip_id = ?1
         ORDER BY tp.id ASC",
    )?;
    let rows = stmt.query_map(params![id], |r| {
        Ok(TripParticipantInfo {
            employee_id: r.get(0)?,
            nip: r.get(1)?,
            name: r.get(2)?,
            name_no_title: r.get(3)?,
            position: r.get(4)?,
            grade: r.get(5)?,
            department_name: r.get(6)?,
            is_active: r.get::<_, i64>(7)? != 0,
            sppd_number: r.get(8)?,
            sppd_date: r.get(9)?,
            tbk_number: r.get(10)?,
            tbk_date: r.get(11)?,
            daily_allowance_per_day: r.get(12)?,
            daily_allowance: r.get(13)?,
            ticket_transport_cost: r.get(14)?,
            taxi_cost: r.get(15)?,
            lodging_cost: r.get(16)?,
            representation_cost: r.get(17)?,
            vehicle_rental_cost: r.get(18)?,
            other_cost: r.get(19)?,
            total_paid: r.get(20)?,
            hotel_name: r.get(21)?,
            hotel_bill_number: r.get(22)?,
            hotel_room_number: r.get(23)?,
            hotel_checkin_date: r.get(24)?,
            hotel_checkout_date: r.get(25)?,
            dep_carrier: r.get(26)?,
            dep_ticket_number: r.get(27)?,
            dep_flight_number: r.get(28)?,
            dep_time: r.get(29)?,
            dep_seat_number: r.get(30)?,
            dep_date: r.get(31)?,
            dep_origin: r.get(32)?,
            dep_destination: r.get(33)?,
            dep_price: r.get(34)?,
            ret_carrier: r.get(35)?,
            ret_ticket_number: r.get(36)?,
            ret_flight_number: r.get(37)?,
            ret_time: r.get(38)?,
            ret_seat_number: r.get(39)?,
            ret_date: r.get(40)?,
            ret_origin: r.get(41)?,
            ret_destination: r.get(42)?,
            ret_price: r.get(43)?,
        })
    })?;

    for r in rows {
        detail.participants.push(r?);
    }

    Ok(detail)
}

fn ensure_participants_valid(
    conn: &Connection,
    participant_ids: &[i64],
    allowed_existing_inactive: &HashSet<i64>,
) -> AppResult<()> {
    for &emp_id in participant_ids {
        let row: Option<(String, i64)> = conn
            .query_row(
                "SELECT name, is_active FROM employees WHERE id = ?1",
                params![emp_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((name, is_active)) = row else {
            return Err(AppError::NotFound(format!(
                "Pegawai dengan ID {} tidak ditemukan",
                emp_id
            )));
        };
        if is_active == 0 && !allowed_existing_inactive.contains(&emp_id) {
            return Err(AppError::Validation(format!(
                "Pegawai '{}' berstatus nonaktif dan tidak dapat dipilih untuk surat tugas baru",
                name
            )));
        }
    }
    Ok(())
}

fn reject_if_overlaps(warnings: &[TripOverlapWarning]) -> AppResult<()> {
    if warnings.is_empty() {
        return Ok(());
    }
    let details: Vec<String> = warnings
        .iter()
        .map(|w| {
            format!(
                "{} sudah memiliki Surat Tugas '{}' ke {} ({} s.d. {})",
                w.employee_name,
                w.conflicting_assignment_number,
                w.conflicting_destination,
                format_dd_mm_yyyy(&w.conflicting_departure_date),
                format_dd_mm_yyyy(&w.conflicting_return_date)
            )
        })
        .collect();
    Err(AppError::Validation(format!(
        "Jadwal perjalanan dinas tumpang tindih ditolak (pegawai tidak boleh melaksanakan 2 perjalanan pada tanggal yang sama): {}",
        details.join("; ")
    )))
}

pub fn create_trip(
    conn: &mut Connection,
    input: &TripInput,
    created_by: Option<i64>,
) -> AppResult<SaveTripResult> {
    let (dep_s, ret_s, duration) = validate_trip_input(input)?;
    let assign_no = input.assignment_number.trim();

    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM official_trips WHERE LOWER(TRIM(assignment_number)) = LOWER(TRIM(?1)))",
        params![assign_no],
        |r| r.get(0),
    )?;
    if exists {
        return Err(AppError::Conflict(format!(
            "Nomor surat tugas '{}' sudah terdaftar",
            assign_no
        )));
    }

    ensure_participants_valid(conn, &input.participant_ids, &HashSet::new())?;

    let overlap_warnings = check_trip_overlaps(
        conn,
        &CheckOverlapInput {
            exclude_trip_id: None,
            departure_date: dep_s.clone(),
            return_date: ret_s.clone(),
            participant_ids: input.participant_ids.clone(),
        },
    )?;
    reject_if_overlaps(&overlap_warnings)?;

    let detail_map: HashMap<i64, &TripParticipantDetailInput> = input
        .participant_details
        .iter()
        .map(|d| (d.employee_id, d))
        .collect();

    let now = now_iso();
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO official_trips (
            assignment_number, assignment_date, trip_type, destination, destination_institution, purpose,
            departure_date, return_date, duration_days, notes, created_by, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
        params![
            assign_no,
            input.assignment_date.trim(),
            input.trip_type.trim(),
            input.destination.trim(),
            input.destination_institution.trim(),
            input.purpose.trim(),
            dep_s,
            ret_s,
            duration,
            input.notes.trim(),
            created_by,
            now
        ],
    )?;
    let trip_id = tx.last_insert_rowid();

    for &emp_id in &input.participant_ids {
        insert_participant_detail(
            &tx,
            trip_id,
            emp_id,
            input.trip_type.trim(),
            duration,
            detail_map.get(&emp_id).copied(),
            &now,
        )?;
    }
    tx.commit()?;

    let trip = get_trip_detail(conn, trip_id)?;
    Ok(SaveTripResult {
        trip,
        overlap_warnings,
    })
}

pub fn update_trip(
    conn: &mut Connection,
    id: i64,
    input: &TripInput,
) -> AppResult<SaveTripResult> {
    let (dep_s, ret_s, duration) = validate_trip_input(input)?;
    let assign_no = input.assignment_number.trim();

    let existing_deleted: Option<Option<String>> = conn
        .query_row(
            "SELECT deleted_at FROM official_trips WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .optional()?;
    let Some(deleted_at) = existing_deleted else {
        return Err(AppError::NotFound("Surat tugas tidak ditemukan".to_string()));
    };
    if deleted_at.is_some() {
        return Err(AppError::Validation(
            "Surat tugas yang sudah dihapus tidak dapat diubah sebelum dipulihkan".to_string(),
        ));
    }

    let dup_id: Option<i64> = conn
        .query_row(
            "SELECT id FROM official_trips WHERE LOWER(TRIM(assignment_number)) = LOWER(TRIM(?1)) AND id != ?2",
            params![assign_no, id],
            |r| r.get(0),
        )
        .optional()?;
    if dup_id.is_some() {
        return Err(AppError::Conflict(format!(
            "Nomor surat tugas '{}' sudah digunakan surat tugas lain",
            assign_no
        )));
    }

    let mut existing_participants = HashSet::new();
    {
        let mut stmt = conn.prepare(
            "SELECT employee_id FROM trip_participants WHERE official_trip_id = ?1",
        )?;
        let rows = stmt.query_map(params![id], |r| r.get::<_, i64>(0))?;
        for r in rows {
            existing_participants.insert(r?);
        }
    }
    ensure_participants_valid(conn, &input.participant_ids, &existing_participants)?;

    let overlap_warnings = check_trip_overlaps(
        conn,
        &CheckOverlapInput {
            exclude_trip_id: Some(id),
            departure_date: dep_s.clone(),
            return_date: ret_s.clone(),
            participant_ids: input.participant_ids.clone(),
        },
    )?;
    reject_if_overlaps(&overlap_warnings)?;

    let detail_map: HashMap<i64, &TripParticipantDetailInput> = input
        .participant_details
        .iter()
        .map(|d| (d.employee_id, d))
        .collect();

    let now = now_iso();
    let tx = conn.transaction()?;
    tx.execute(
        "UPDATE official_trips
         SET assignment_number = ?1, assignment_date = ?2, trip_type = ?3, destination = ?4,
             destination_institution = ?5, purpose = ?6, departure_date = ?7, return_date = ?8,
             duration_days = ?9, notes = ?10, updated_at = ?11
         WHERE id = ?12",
        params![
            assign_no,
            input.assignment_date.trim(),
            input.trip_type.trim(),
            input.destination.trim(),
            input.destination_institution.trim(),
            input.purpose.trim(),
            dep_s,
            ret_s,
            duration,
            input.notes.trim(),
            now,
            id
        ],
    )?;

    tx.execute(
        "DELETE FROM trip_participants WHERE official_trip_id = ?1",
        params![id],
    )?;
    for &emp_id in &input.participant_ids {
        insert_participant_detail(
            &tx,
            id,
            emp_id,
            input.trip_type.trim(),
            duration,
            detail_map.get(&emp_id).copied(),
            &now,
        )?;
    }
    tx.commit()?;

    let trip = get_trip_detail(conn, id)?;
    Ok(SaveTripResult {
        trip,
        overlap_warnings,
    })
}

pub fn soft_delete_trip(conn: &Connection, id: i64) -> AppResult<String> {
    let assign_no: Option<String> = conn
        .query_row(
            "SELECT assignment_number FROM official_trips WHERE id = ?1 AND deleted_at IS NULL",
            params![id],
            |r| r.get(0),
        )
        .optional()?;
    let Some(number) = assign_no else {
        return Err(AppError::NotFound(
            "Surat tugas aktif tidak ditemukan".to_string(),
        ));
    };

    let now = now_iso();
    conn.execute(
        "UPDATE official_trips SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
        params![now, id],
    )?;
    Ok(number)
}

pub fn restore_deleted_trip(conn: &Connection, id: i64) -> AppResult<OfficialTripDetail> {
    let now = now_iso();
    let changed = conn.execute(
        "UPDATE official_trips SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NOT NULL",
        params![now, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(
            "Surat tugas terhapus tidak ditemukan".to_string(),
        ));
    }
    get_trip_detail(conn, id)
}
