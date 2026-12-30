#[cfg(test)]
mod integration_tests {
    use std::collections::HashMap;
    use std::path::PathBuf;

    use crate::database::connection::{initialize_in_memory_for_test, open_configured_connection};
    use crate::database::migrations::run_migrations;
    use crate::models::auth::OpdSettings;
    use crate::models::department::DepartmentInput;
    use crate::models::employee::EmployeeInput;
    use crate::models::evidence::UploadEvidenceInput;
    use crate::models::import::ImportColumnMapping;
    use crate::models::report::ReportFilter;
    use crate::models::trip::{TripFilter, TripInput, TripParticipantDetailInput};
    use crate::repositories::{
        auth_repo, dashboard_repo, department_repo, employee_repo, evidence_repo, report_repo,
        trip_repo,
    };
    use crate::services::{backup_service, export_service, import_service};
    use crate::utils::password::verify_password;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sail_sppd_test_{}_{}",
            name,
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn test_migrations_and_default_seed() {
        let conn = initialize_in_memory_for_test().unwrap();
        let admin = auth_repo::find_user_by_username(&conn, "admin")
            .unwrap()
            .expect("default admin seeded");
        assert!(verify_password("admin123", &admin.password_hash));

        let opd = auth_repo::get_opd_settings(&conn).unwrap();
        assert!(opd.opd_name.contains("BKAD"));
    }

    #[test]
    fn test_employees_trips_statistics_and_soft_delete() {
        let mut conn = initialize_in_memory_for_test().unwrap();

        let dept = department_repo::create_department(
            &conn,
            &DepartmentInput {
                name: "Bidang Anggaran".to_string(),
                description: "Pengelolaan APBD".to_string(),
                is_active: true,
            },
        )
        .unwrap();

        let emp1 = employee_repo::create_employee(
            &conn,
            &EmployeeInput {
                nip: Some("198501012010011001".to_string()),
                name: "Budi Santoso".to_string(),
                name_no_title: "BUDI SANTOSO".to_string(),
                position: "Analis".to_string(),
                rank: "Penata".to_string(),
                grade: "III/c".to_string(),
                department_id: Some(dept.id),
                is_active: true,
            },
        )
        .unwrap();

        // Multiple employees without NIP are allowed
        let emp2 = employee_repo::create_employee(
            &conn,
            &EmployeeInput {
                nip: None,
                name: "Siti Aminah".to_string(),
                name_no_title: "SITI AMINAH".to_string(),
                position: "Staf".to_string(),
                rank: "".to_string(),
                grade: "".to_string(),
                department_id: Some(dept.id),
                is_active: true,
            },
        )
        .unwrap();
        let emp3 = employee_repo::create_employee(
            &conn,
            &EmployeeInput {
                nip: Some("   ".to_string()),
                name: "Andi Nonaktif".to_string(),
                name_no_title: "ANDI NONAKTIF".to_string(),
                position: "Staf".to_string(),
                rank: "".to_string(),
                grade: "".to_string(),
                department_id: Some(dept.id),
                is_active: false,
            },
        )
        .unwrap();

        // Inactive employee rejected on new trip
        let err_inactive = trip_repo::create_trip(
            &mut conn,
            &TripInput {
                assignment_number: "ST-000".to_string(),
                assignment_date: "2026-03-01".to_string(),
                trip_type: "dalam_daerah".to_string(),
                destination: "Kecamatan A".to_string(),
                destination_institution: "Kecamatan A".to_string(),
                purpose: "Monitoring".to_string(),
                departure_date: "2026-03-02".to_string(),
                return_date: "2026-03-02".to_string(),
                notes: "".to_string(),
                participant_ids: vec![emp3.id],
                participant_details: vec![],
            },
            Some(1),
        );
        assert!(err_inactive.is_err());

        // Valid multi-participant trip (3 days inclusive: 10..12)
        let saved = trip_repo::create_trip(
            &mut conn,
            &TripInput {
                assignment_number: "090/001/BKAD/2026".to_string(),
                assignment_date: "2026-03-09".to_string(),
                trip_type: "luar_daerah".to_string(),
                destination: "Jakarta".to_string(),
                destination_institution: "Kementerian Dalam Negeri".to_string(),
                purpose: "Konsultasi Kemendagri".to_string(),
                departure_date: "2026-03-10".to_string(),
                return_date: "2026-03-12".to_string(),
                notes: "".to_string(),
                participant_ids: vec![emp1.id, emp2.id],
                participant_details: vec![TripParticipantDetailInput {
                    employee_id: emp1.id,
                    sppd_number: "900/1/4.4.03/2026".to_string(),
                    tbk_number: "00008".to_string(),
                    daily_allowance: 1_590_000,
                    ticket_transport_cost: 2_151_395,
                    lodging_cost: 595_200,
                    ..Default::default()
                }],
            },
            Some(1),
        )
        .unwrap();
        assert_eq!(saved.trip.duration_days, 3);
        assert_eq!(saved.trip.participants.len(), 2);
        assert_eq!(saved.trip.participants[0].total_paid, 4_336_595);

        // Overlapping trip when emp1 has another trip on 2026-03-11..13 MUST BE REJECTED
        let overlap_err = trip_repo::create_trip(
            &mut conn,
            &TripInput {
                assignment_number: "090/002-CONFLICT/BKAD/2026".to_string(),
                assignment_date: "2026-03-10".to_string(),
                trip_type: "dalam_daerah".to_string(),
                destination: "Kecamatan B".to_string(),
                destination_institution: "Kantor Camat".to_string(),
                purpose: "Verifikasi".to_string(),
                departure_date: "2026-03-11".to_string(),
                return_date: "2026-03-13".to_string(),
                notes: "".to_string(),
                participant_ids: vec![emp1.id],
                participant_details: vec![],
            },
            Some(1),
        );
        assert!(overlap_err.is_err());

        // Non-overlapping trip on 2026-03-15..17 succeeds
        let saved2 = trip_repo::create_trip(
            &mut conn,
            &TripInput {
                assignment_number: "090/002/BKAD/2026".to_string(),
                assignment_date: "2026-03-10".to_string(),
                trip_type: "dalam_daerah".to_string(),
                destination: "Kecamatan B".to_string(),
                destination_institution: "Kantor Camat".to_string(),
                purpose: "Verifikasi".to_string(),
                departure_date: "2026-03-15".to_string(),
                return_date: "2026-03-17".to_string(),
                notes: "".to_string(),
                participant_ids: vec![emp1.id],
                participant_details: vec![],
            },
            Some(1),
        )
        .unwrap();
        assert_eq!(saved2.overlap_warnings.len(), 0);

        // Check dashboard summary (2 unique trips, 3 participations)
        let summary = dashboard_repo::get_dashboard_summary(&conn, Some(2026), None).unwrap();
        assert_eq!(summary.total_trips, 2);
        assert_eq!(summary.total_participations, 3);

        // Check employee-filtered dashboard summary & per-employee dalam/luar breakdown
        let emp1_summary = dashboard_repo::get_dashboard_summary(&conn, Some(2026), Some(emp1.id)).unwrap();
        assert_eq!(emp1_summary.total_trips, 2);
        assert_eq!(emp1_summary.employee_recap.len(), 1);
        assert_eq!(emp1_summary.employee_recap[0].dalam_daerah_count, 1);
        assert_eq!(emp1_summary.employee_recap[0].luar_daerah_count, 1);

        // Soft delete trip 2 -> excluded from stats & active lists
        trip_repo::soft_delete_trip(&conn, saved2.trip.id).unwrap();
        let summary_after = dashboard_repo::get_dashboard_summary(&conn, Some(2026), None).unwrap();
        assert_eq!(summary_after.total_trips, 1);
        assert_eq!(summary_after.total_participations, 2);

        let trips = trip_repo::list_trips(&conn, &TripFilter::default()).unwrap();
        assert_eq!(trips.len(), 1);
    }

    #[test]
    fn test_excel_template_import_export_and_backup_restore() {
        let dir = temp_dir("e2e");
        let db_path = dir.join("main.sqlite");
        let backups_dir = dir.join("backups");
        let imports_dir = dir.join("imports");
        std::fs::create_dir_all(&backups_dir).unwrap();
        std::fs::create_dir_all(&imports_dir).unwrap();

        let mut conn = open_configured_connection(&db_path).unwrap();
        run_migrations(&mut conn).unwrap();

        // Create two employees so trip template sample rows match
        employee_repo::create_employee(
            &conn,
            &EmployeeInput {
                nip: Some("198501012010011001".to_string()),
                name: "Budi Santoso, S.E.".to_string(),
                name_no_title: "BUDI SANTOSO".to_string(),
                position: "Analis Keuangan".to_string(),
                rank: "Penata".to_string(),
                grade: "III/c".to_string(),
                department_id: None,
                is_active: true,
            },
        )
        .unwrap();
        employee_repo::create_employee(
            &conn,
            &EmployeeInput {
                nip: None,
                name: "Siti Aminah".to_string(),
                name_no_title: "SITI AMINAH".to_string(),
                position: "Bendahara".to_string(),
                rank: "".to_string(),
                grade: "".to_string(),
                department_id: None,
                is_active: true,
            },
        )
        .unwrap();

        // Generate trips template and import it!
        let tpl_path = dir.join("template_trips.xlsx");
        import_service::generate_import_template("trips", tpl_path.to_str().unwrap()).unwrap();
        let wb = import_service::inspect_workbook(tpl_path.to_str().unwrap()).unwrap();
        assert_eq!(wb.sheet_names[0], "Template_Surat_Tugas");

        let mut mapping = HashMap::new();
        mapping.insert("assignmentNumber".to_string(), Some("Nomor Surat Tugas".to_string()));
        mapping.insert("assignmentDate".to_string(), Some("Tanggal Surat Tugas".to_string()));
        mapping.insert("tripType".to_string(), Some("Jenis Perjalanan".to_string()));
        mapping.insert("destination".to_string(), Some("Tujuan".to_string()));
        mapping.insert("purpose".to_string(), Some("Keperluan".to_string()));
        mapping.insert("departureDate".to_string(), Some("Tanggal Berangkat".to_string()));
        mapping.insert("returnDate".to_string(), Some("Tanggal Kembali".to_string()));
        mapping.insert("participantNip".to_string(), Some("NIP Peserta".to_string()));
        mapping.insert("participantName".to_string(), Some("Nama Peserta".to_string()));
        mapping.insert("notes".to_string(), Some("Catatan".to_string()));

        let cfg = ImportColumnMapping {
            mode: "trips".to_string(),
            sheet_name: "Template_Surat_Tugas".to_string(),
            mapping,
            resolutions: None,
        };
        let preview = import_service::preview_import(&conn, tpl_path.to_str().unwrap(), &cfg).unwrap();
        assert_eq!(preview.error_count, 0);
        assert_eq!(preview.grouped_trip_count, 1);

        let commit = import_service::commit_import(
            &mut conn,
            tpl_path.to_str().unwrap(),
            &cfg,
            Some(1),
            &imports_dir,
        )
        .unwrap();
        assert_eq!(commit.imported_count, 1);
        assert_eq!(commit.participant_links_created, 2);

        // Export reports in XLSX, CSV, PDF
        let report_data = report_repo::build_report_data(
            &conn,
            &ReportFilter {
                report_type: Some("all_trips".to_string()),
                ..Default::default()
            },
        )
        .unwrap();

        let emp_history = report_repo::build_report_data(
            &conn,
            &ReportFilter {
                report_type: Some("employee_history".to_string()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            emp_history.columns,
            vec![
                "No",
                "No. Surat Tugas",
                "Nama",
                "NIP",
                "Bidang",
                "Tujuan",
                "Keperluan",
                "Dalam Daerah",
                "Luar Daerah",
                "Total Perjalanan",
            ]
        );
        assert_eq!(emp_history.rows.len(), 2);
        assert_eq!(emp_history.rows[0][7], "0"); // Luar Daerah trip -> Dalam Daerah = 0
        assert_eq!(emp_history.rows[0][8], "1"); // Luar Daerah = 1
        assert_eq!(emp_history.rows[0][9], "1"); // Total Perjalanan = 1
        let opd = auth_repo::get_opd_settings(&conn).unwrap();

        let xlsx_path = dir.join("laporan.xlsx");
        let csv_path = dir.join("laporan.csv");
        let pdf_path = dir.join("laporan.pdf");

        export_service::export_to_xlsx(&report_data, &opd, xlsx_path.to_str().unwrap()).unwrap();
        export_service::export_to_csv(&report_data, csv_path.to_str().unwrap()).unwrap();
        export_service::export_to_pdf(&report_data, &opd, pdf_path.to_str().unwrap()).unwrap();

        assert!(xlsx_path.exists());
        assert!(csv_path.exists());
        assert!(pdf_path.exists());

        // BPK Lampiran 8a & 8b export test (2 sheets in XLSX, 2 files in PDF)
        let bpk_data = report_repo::build_bpk_report_data(
            &conn,
            &ReportFilter {
                year: Some(2026),
                ..Default::default()
            },
            &opd,
        )
        .unwrap();
        assert_eq!(bpk_data.luar_daerah_rows.len(), 2);

        let bpk_xlsx = dir.join("bpk_rekap.xlsx");
        let bpk_pdf = dir.join("bpk_rekap.pdf");
        let res_xlsx = export_service::export_bpk_to_xlsx(&bpk_data, &opd, bpk_xlsx.to_str().unwrap()).unwrap();
        let res_pdf = export_service::export_bpk_to_pdfs(&bpk_data, &opd, bpk_pdf.to_str().unwrap()).unwrap();
        assert!(bpk_xlsx.exists());
        assert_eq!(res_pdf.extra_paths.len(), 2);
        assert!(PathBuf::from(&res_pdf.extra_paths[0]).exists());
        assert!(PathBuf::from(&res_pdf.extra_paths[1]).exists());
        let _ = res_xlsx;

        // Backup & Restore test
        let bk_path = backups_dir.join("manual_backup.sqlite");
        backup_service::create_backup(&conn, &bk_path, Some(1)).unwrap();
        let val = backup_service::validate_backup_file(&bk_path).unwrap();
        assert!(val.valid);
        assert_eq!(val.employee_count, 2);
        assert_eq!(val.trip_count, 1);

        // Mutate DB (delete the trip) then restore from backup
        conn.execute("DELETE FROM trip_participants", []).unwrap();
        conn.execute("DELETE FROM official_trips", []).unwrap();
        let restored = backup_service::restore_backup(&mut conn, &bk_path, &backups_dir, Some(1)).unwrap();
        assert_eq!(restored.trip_count, 1);
        assert!(PathBuf::from(restored.safety_backup_path).exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_destination_regex_report_bpk_import_and_evidence_pdf() {
        let dir = temp_dir("features");
        let evidences_dir = dir.join("evidences");
        let imports_dir = dir.join("imports");
        std::fs::create_dir_all(&evidences_dir).unwrap();
        std::fs::create_dir_all(&imports_dir).unwrap();

        let mut conn = initialize_in_memory_for_test().unwrap();

        // 1. Test BPK Lampiran 8a & 8b round-trip import into empty DB (auto-creates employees/depts)
        let bpk_tpl = dir.join("rekap_perjalanan_dinas_lampiran_8a_8b.xlsx");
        import_service::generate_import_template("bpk_lampiran", bpk_tpl.to_str().unwrap())
            .unwrap();
        let bpk_cfg = ImportColumnMapping {
            mode: "bpk_lampiran".to_string(),
            sheet_name: "LAMPIRAN 8a".to_string(),
            mapping: HashMap::new(),
            resolutions: None,
        };
        let bpk_prev =
            import_service::preview_import(&conn, bpk_tpl.to_str().unwrap(), &bpk_cfg).unwrap();
        assert_eq!(bpk_prev.error_count, 0);
        assert_eq!(bpk_prev.grouped_trip_count, 2); // 1 row in 8a + 1 row in 8b

        let bpk_commit = import_service::commit_import(
            &mut conn,
            bpk_tpl.to_str().unwrap(),
            &bpk_cfg,
            Some(1),
            &imports_dir,
        )
        .unwrap();
        assert_eq!(bpk_commit.imported_count, 2);
        assert_eq!(bpk_commit.participant_links_created, 2);

        let opd: OpdSettings = auth_repo::get_opd_settings(&conn).unwrap();
        let bpk_out = report_repo::build_bpk_report_data(
            &conn,
            &ReportFilter {
                year: Some(2026),
                ..Default::default()
            },
            &opd,
        )
        .unwrap();
        assert_eq!(bpk_out.luar_daerah_rows.len(), 1);
        assert_eq!(bpk_out.dalam_daerah_rows.len(), 1);
        assert_eq!(bpk_out.luar_daerah_rows[0].hotel_name, "Hotel Contoh");
        assert_eq!(bpk_out.luar_daerah_rows[0].total_paid, 4_336_595);

        // 2. Test Regex Destination Recap ("Jakarta", "JAKARTA", "  jakarta  ") with month & employee detail
        let emp = employee_repo::list_employees(&conn, &Default::default())
            .unwrap()
            .into_iter()
            .find(|e| e.name_no_title == "BUDI SANTOSO")
            .unwrap();
        for (idx, (dest, d1)) in [
            ("JAKARTA", "2026-02-12"),
            ("  jakarta  ", "2026-02-20"),
        ]
        .iter()
        .enumerate()
        {
            trip_repo::create_trip(
                &mut conn,
                &TripInput {
                    assignment_number: format!("ST-REGEX-{}", idx),
                    assignment_date: d1.to_string(),
                    trip_type: "luar_daerah".to_string(),
                    destination: dest.to_string(),
                    destination_institution: "Kemendagri".to_string(),
                    purpose: "Koordinasi".to_string(),
                    departure_date: d1.to_string(),
                    return_date: d1.to_string(),
                    notes: "".to_string(),
                    participant_ids: vec![emp.id],
                    participant_details: vec![],
                },
                Some(1),
            )
            .unwrap();
        }

        let dest_report = report_repo::build_report_data(
            &conn,
            &ReportFilter {
                report_type: Some("destination_recap".to_string()),
                year: Some(2026),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            dest_report.columns,
            vec![
                "No",
                "Tujuan Perjalanan",
                "Jumlah Kunjungan",
                "Dalam Daerah",
                "Luar Daerah",
                "Total Peserta",
                "Total Hari",
            ]
        );
        let jakarta_summary = dest_report
            .rows
            .iter()
            .find(|r| r[1].eq_ignore_ascii_case("jakarta"))
            .expect("Jakarta summary row");
        assert_eq!(jakarta_summary[2], "3"); // 1 from 8a + 2 added ("JAKARTA", "  jakarta  ")

        let dest_detail_report = report_repo::build_report_data(
            &conn,
            &ReportFilter {
                report_type: Some("destination_employee_detail".to_string()),
                year: Some(2026),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            dest_detail_report.columns,
            vec![
                "No",
                "Periode Bulan",
                "Tujuan Perjalanan",
                "Nama Pegawai",
                "NIP",
                "Dalam Daerah",
                "Luar Daerah",
                "Jumlah Kunjungan",
                "Total Hari",
                "No. Surat Tugas",
            ]
        );
        let jakarta_row = dest_detail_report
            .rows
            .iter()
            .find(|r| r[2].eq_ignore_ascii_case("jakarta") && r[3] == "BUDI SANTOSO")
            .expect("Jakarta row for BUDI SANTOSO in Februari 2026");
        assert_eq!(jakarta_row[1], "Februari 2026");
        assert_eq!(jakarta_row[7], "3"); // 1 from 8a (2026-02-03) + 2 added in Feb 2026

        let dest_xlsx = dir.join("rekap_tujuan.xlsx");
        let dest_pdf = dir.join("rekap_tujuan.pdf");
        export_service::export_to_xlsx(&dest_report, &opd, dest_xlsx.to_str().unwrap()).unwrap();
        export_service::export_to_pdf(&dest_report, &opd, dest_pdf.to_str().unwrap()).unwrap();
        assert!(dest_xlsx.exists());
        assert!(dest_pdf.exists());

        // 3. Test PDF Evidence validation & CRUD
        let bad_ext = dir.join("note.txt");
        std::fs::write(&bad_ext, b"hello").unwrap();
        assert!(evidence_repo::upload_evidence(
            &conn,
            &evidences_dir,
            &UploadEvidenceInput {
                official_trip_id: None,
                title: "Invalid ext".to_string(),
                source_path: bad_ext.to_string_lossy().to_string(),
                notes: "".to_string(),
            },
            Some(1)
        )
        .is_err());

        let too_big = dir.join("oversized.pdf");
        let mut big_bytes = b"%PDF-1.4\n".to_vec();
        big_bytes.resize((10 * 1024 * 1024) + 100, b'0');
        std::fs::write(&too_big, &big_bytes).unwrap();
        assert!(evidence_repo::upload_evidence(
            &conn,
            &evidences_dir,
            &UploadEvidenceInput {
                official_trip_id: None,
                title: "Too big".to_string(),
                source_path: too_big.to_string_lossy().to_string(),
                notes: "".to_string(),
            },
            Some(1)
        )
        .is_err());

        let valid_pdf = dir.join("laporan_sppd.pdf");
        std::fs::write(&valid_pdf, b"%PDF-1.4\n%Valid test PDF\n%%EOF").unwrap();
        let saved_ev = evidence_repo::upload_evidence(
            &conn,
            &evidences_dir,
            &UploadEvidenceInput {
                official_trip_id: Some(1),
                title: "Bukti Laporan Jakarta".to_string(),
                source_path: valid_pdf.to_string_lossy().to_string(),
                notes: "Lampiran PDF".to_string(),
            },
            Some(1),
        )
        .unwrap();
        assert_eq!(saved_ev.title, "Bukti Laporan Jakarta");
        assert_eq!(
            evidence_repo::list_evidences(&conn, Some("Jakarta"), None)
                .unwrap()
                .len(),
            1
        );
        let payload = evidence_repo::get_evidence_pdf_data(&conn, saved_ev.id).unwrap();
        assert!(!payload.data_base64.is_empty());

        evidence_repo::delete_evidence(&conn, saved_ev.id, Some(1)).unwrap();
        assert_eq!(
            evidence_repo::list_evidences(&conn, None, None)
                .unwrap()
                .len(),
            0
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
