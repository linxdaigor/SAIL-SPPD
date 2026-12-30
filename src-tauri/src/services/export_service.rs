use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use printpdf::image_crate;
use printpdf::{BuiltinFont, Color, Image, ImageTransform, Line, Mm, PdfDocument, PdfLayerReference, Point, Rgb};
use rust_xlsxwriter::{Color as XlsxColor, Format, FormatAlign, FormatBorder, Workbook};

use crate::error::{AppError, AppResult};
use crate::models::auth::OpdSettings;
use crate::models::report::{ExportResult, ReportTableData};
use crate::utils::date::{format_indonesian_date, today_iso};

pub fn export_to_xlsx(
    report: &ReportTableData,
    opd: &OpdSettings,
    dest_path: &str,
) -> AppResult<ExportResult> {
    let mut workbook = Workbook::new();
    let ws = workbook.add_worksheet();
    ws.set_name("Laporan")
        .map_err(|e| AppError::Export(e.to_string()))?;

    let title_fmt = Format::new().set_bold().set_font_size(13);
    let subtitle_fmt = Format::new().set_font_size(10).set_italic();
    let th_fmt = Format::new()
        .set_bold()
        .set_font_color(XlsxColor::White)
        .set_background_color(XlsxColor::RGB(0x7A0C1E))
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);
    let td_fmt = Format::new()
        .set_border(FormatBorder::Thin)
        .set_text_wrap();
    let td_num_fmt = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);

    ws.write_string_with_format(0, 0, &opd.opd_name, &title_fmt)
        .map_err(|e| AppError::Export(e.to_string()))?;
    ws.write_string_with_format(1, 0, &report.title, &title_fmt)
        .map_err(|e| AppError::Export(e.to_string()))?;
    ws.write_string_with_format(
        2,
        0,
        format!(
            "Periode: {} | Dicetak: {}",
            report.period_label,
            format_indonesian_date(&today_iso())
        ),
        &subtitle_fmt,
    )
    .map_err(|e| AppError::Export(e.to_string()))?;

    let header_row = 4u32;
    let mut col_widths: Vec<f64> = report
        .columns
        .iter()
        .map(|c| (c.chars().count() as f64 + 4.0).max(8.0))
        .collect();

    for (c_idx, col) in report.columns.iter().enumerate() {
        ws.write_string_with_format(header_row, c_idx as u16, col, &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
    }

    for (r_idx, row) in report.rows.iter().enumerate() {
        let excel_row = header_row + 1 + r_idx as u32;
        for (c_idx, val) in row.iter().enumerate() {
            let col_name = report.columns.get(c_idx).map(String::as_str).unwrap_or("");
            let is_numeric_col = matches!(
                col_name,
                "No" | "Hari" | "Dalam Daerah" | "Luar Daerah" | "Total Perjalanan"
                    | "Total Hari" | "Jumlah Surat Tugas" | "Surat Tugas Unik"
                    | "Total Partisipasi" | "Partisipasi Pegawai" | "Total Hari Pegawai"
                    | "Jumlah Kunjungan" | "Total Peserta"
            );
            if is_numeric_col {
                if let Ok(num) = val.parse::<f64>() {
                    ws.write_number_with_format(excel_row, c_idx as u16, num, &td_num_fmt)
                        .map_err(|e| AppError::Export(e.to_string()))?;
                } else {
                    ws.write_string_with_format(excel_row, c_idx as u16, val, &td_fmt)
                        .map_err(|e| AppError::Export(e.to_string()))?;
                }
            } else {
                ws.write_string_with_format(excel_row, c_idx as u16, val, &td_fmt)
                    .map_err(|e| AppError::Export(e.to_string()))?;
            }
            let w = (val.chars().count() as f64 + 3.0).min(45.0);
            if c_idx < col_widths.len() && w > col_widths[c_idx] {
                col_widths[c_idx] = w;
            }
        }
    }

    for (c_idx, w) in col_widths.into_iter().enumerate() {
        ws.set_column_width(c_idx as u16, w)
            .map_err(|e| AppError::Export(e.to_string()))?;
    }

    workbook
        .save(dest_path)
        .map_err(|e| AppError::Export(format!("Gagal menyimpan file XLSX: {}", e)))?;

    Ok(ExportResult {
        file_path: dest_path.to_string(),
        extra_paths: Vec::new(),
        format: "xlsx".to_string(),
        row_count: report.total_rows,
    })
}

pub fn export_to_csv(report: &ReportTableData, dest_path: &str) -> AppResult<ExportResult> {
    use std::io::Write;
    let mut file = File::create(dest_path)
        .map_err(|e| AppError::Export(format!("Gagal membuat file CSV: {}", e)))?;
    // UTF-8 BOM for clean Excel opening on Windows
    file.write_all(&[0xEF, 0xBB, 0xBF])
        .map_err(|e| AppError::Export(e.to_string()))?;

    let mut wtr = csv::Writer::from_writer(file);
    wtr.write_record(&report.columns)
        .map_err(|e| AppError::Export(e.to_string()))?;
    for row in &report.rows {
        wtr.write_record(row)
            .map_err(|e| AppError::Export(e.to_string()))?;
    }
    wtr.flush().map_err(|e| AppError::Export(e.to_string()))?;

    Ok(ExportResult {
        file_path: dest_path.to_string(),
        extra_paths: Vec::new(),
        format: "csv".to_string(),
        row_count: report.total_rows,
    })
}

fn sanitize_pdf_text(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii() || ('\u{00A0}'..='\u{00FF}').contains(&c) {
                c
            } else {
                ' '
            }
        })
        .collect()
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let cleaned = sanitize_pdf_text(text);
    if max_chars <= 3 || cleaned.chars().count() <= max_chars {
        return vec![cleaned];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in cleaned.split_whitespace() {
        if current.is_empty() {
            if word.chars().count() > max_chars {
                let mut chunk = String::new();
                for ch in word.chars() {
                    chunk.push(ch);
                    if chunk.chars().count() >= max_chars {
                        lines.push(chunk);
                        chunk = String::new();
                    }
                }
                current = chunk;
            } else {
                current = word.to_string();
            }
        } else if current.chars().count() + 1 + word.chars().count() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(current);
            current = word.to_string();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn draw_line(layer: &PdfLayerReference, x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32) {
    layer.set_outline_thickness(thickness);
    let line = Line {
        points: vec![
            (Point::new(Mm(x1), Mm(y1)), false),
            (Point::new(Mm(x2), Mm(y2)), false),
        ],
        is_closed: false,
    };
    layer.add_line(line);
}

pub fn export_to_pdf(
    report: &ReportTableData,
    opd: &OpdSettings,
    dest_path: &str,
) -> AppResult<ExportResult> {
    // A4 Landscape: 297 x 210 mm
    let page_w = 297.0f32;
    let page_h = 210.0f32;
    let margin_x = 14.0f32;
    let usable_w = page_w - 2.0 * margin_x;

    let (doc, page1, layer1) = PdfDocument::new(
        &sanitize_pdf_text(&report.title),
        Mm(page_w),
        Mm(page_h),
        "Layer 1",
    );

    let font_reg = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| AppError::Export(format!("Gagal memuat font PDF: {}", e)))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| AppError::Export(format!("Gagal memuat font bold PDF: {}", e)))?;

    let mut current_layer = doc.get_page(page1).get_layer(layer1);
    let mut y = page_h - 14.0;

    // Optional OPD Logo
    let mut header_text_x = margin_x;
    if let Some(ref logo_path) = opd.logo_path {
        let p = Path::new(logo_path);
        if p.exists() {
            if let Ok(dyn_img) = image_crate::open(p) {
                let img = Image::from_dynamic_image(&dyn_img);
                let target_mm = 16.0f32;
                let w_px = dyn_img.width().max(1) as f32;
                let h_px = dyn_img.height().max(1) as f32;
                // printpdf default DPI is 300: 1 px = 25.4 / 300 mm
                let px_to_mm = 25.4 / 300.0;
                let natural_h_mm = h_px * px_to_mm;
                let scale = target_mm / natural_h_mm;
                let rendered_w_mm = w_px * px_to_mm * scale;

                img.add_to_layer(
                    current_layer.clone(),
                    ImageTransform {
                        translate_x: Some(Mm(margin_x)),
                        translate_y: Some(Mm(page_h - 12.0 - target_mm)),
                        scale_x: Some(scale),
                        scale_y: Some(scale),
                        ..Default::default()
                    },
                );
                header_text_x = margin_x + rendered_w_mm + 4.0;
            }
        }
    }

    // OPD Header
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.48, 0.05, 0.12, None)));
    current_layer.use_text(
        sanitize_pdf_text(&opd.opd_name),
        13.0,
        Mm(header_text_x),
        Mm(y - 4.0),
        &font_bold,
    );

    let mut sub_lines = Vec::new();
    if !opd.address.trim().is_empty() {
        sub_lines.push(opd.address.trim().to_string());
    }
    let mut contact = Vec::new();
    if !opd.phone.trim().is_empty() {
        contact.push(format!("Telp: {}", opd.phone.trim()));
    }
    if !opd.email.trim().is_empty() {
        contact.push(format!("Email: {}", opd.email.trim()));
    }
    if !contact.is_empty() {
        sub_lines.push(contact.join(" | "));
    }

    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.25, 0.30, 0.38, None)));
    for (idx, line) in sub_lines.iter().take(2).enumerate() {
        current_layer.use_text(
            sanitize_pdf_text(line),
            8.5,
            Mm(header_text_x),
            Mm(y - 9.0 - (idx as f32 * 4.0)),
            &font_reg,
        );
    }

    y -= 20.0;
    current_layer.set_outline_color(Color::Rgb(Rgb::new(0.48, 0.05, 0.12, None)));
    draw_line(&current_layer, margin_x, y, page_w - margin_x, y, 1.2);
    y -= 7.0;

    // Report Title & Metadata
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.07, 0.09, 0.15, None)));
    current_layer.use_text(
        sanitize_pdf_text(&report.title),
        12.0,
        Mm(margin_x),
        Mm(y),
        &font_bold,
    );
    y -= 5.0;
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.30, 0.35, 0.42, None)));
    current_layer.use_text(
        sanitize_pdf_text(&format!(
            "Periode: {}   |   Tanggal Cetak: {}",
            report.period_label,
            format_indonesian_date(&today_iso())
        )),
        8.5,
        Mm(margin_x),
        Mm(y),
        &font_reg,
    );
    y -= 6.0;

    // Compute proportional column widths
    let col_count = report.columns.len().max(1);
    let mut weights: Vec<f32> = report
        .columns
        .iter()
        .enumerate()
        .map(|(i, c)| {
            if i == 0 && c == "No" {
                4.0
            } else if c == "Hari" || c == "Total Hari" {
                7.0
            } else if c == "Dalam Daerah"
                || c == "Luar Daerah"
                || c == "Total Perjalanan"
                || c == "Jumlah Kunjungan"
            {
                8.5
            } else if c == "Periode Bulan" || c.contains("Tgl") || c.contains("Berangkat") || c.contains("Kembali") {
                11.0
            } else if c.contains("Keperluan") || c.contains("Peserta") || c.contains("Tujuan") || c.contains("No. Surat") {
                17.5
            } else if c.contains("Nama") {
                15.0
            } else {
                13.0
            }
        })
        .collect();
    let total_w: f32 = weights.iter().sum();
    for w in &mut weights {
        *w = (*w / total_w) * usable_w;
    }

    let draw_table_header = |layer: &PdfLayerReference, top_y: f32| -> f32 {
        let header_h = 7.5f32;
        layer.set_outline_color(Color::Rgb(Rgb::new(0.48, 0.05, 0.12, None)));
        draw_line(layer, margin_x, top_y, page_w - margin_x, top_y, 0.8);
        draw_line(
            layer,
            margin_x,
            top_y - header_h,
            page_w - margin_x,
            top_y - header_h,
            0.8,
        );
        layer.set_fill_color(Color::Rgb(Rgb::new(0.48, 0.05, 0.12, None)));

        let mut x = margin_x;
        for (i, col) in report.columns.iter().enumerate() {
            let cw = weights.get(i).copied().unwrap_or(usable_w / col_count as f32);
            let max_chars = ((cw - 2.0) / 1.75).floor().max(3.0) as usize;
            let text = wrap_text(col, max_chars).into_iter().next().unwrap_or_default();
            layer.use_text(text, 7.8, Mm(x + 1.2), Mm(top_y - 5.0), &font_bold);
            x += cw;
        }
        top_y - header_h
    };

    y = draw_table_header(&current_layer, y);

    let line_h = 3.8f32;
    let bottom_limit = 16.0f32;

    if report.rows.is_empty() {
        current_layer.set_fill_color(Color::Rgb(Rgb::new(0.4, 0.45, 0.5, None)));
        current_layer.use_text(
            "Tidak ada data untuk filter yang dipilih.",
            9.0,
            Mm(margin_x + 2.0),
            Mm(y - 7.0),
            &font_reg,
        );
        y -= 12.0;
    } else {
        for row in &report.rows {
            let mut wrapped_cells: Vec<Vec<String>> = Vec::with_capacity(col_count);
            let mut max_lines = 1usize;
            for (i, val) in row.iter().enumerate() {
                let cw = weights.get(i).copied().unwrap_or(usable_w / col_count as f32);
                let max_chars = ((cw - 2.0) / 1.65).floor().max(3.0) as usize;
                let lines = wrap_text(val, max_chars);
                if lines.len() > max_lines {
                    max_lines = lines.len();
                }
                wrapped_cells.push(lines);
            }
            let row_h = (max_lines as f32 * line_h) + 3.0;

            if y - row_h < bottom_limit {
                let (next_page, next_layer) =
                    doc.add_page(Mm(page_w), Mm(page_h), "Layer 1");
                current_layer = doc.get_page(next_page).get_layer(next_layer);
                y = page_h - 16.0;
                y = draw_table_header(&current_layer, y);
            }

            current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.12, 0.16, None)));
            let mut x = margin_x;
            for (i, lines) in wrapped_cells.iter().enumerate() {
                let cw = weights.get(i).copied().unwrap_or(usable_w / col_count as f32);
                for (li, text) in lines.iter().enumerate() {
                    current_layer.use_text(
                        text,
                        7.5,
                        Mm(x + 1.2),
                        Mm(y - 4.0 - (li as f32 * line_h)),
                        &font_reg,
                    );
                }
                x += cw;
            }
            y -= row_h;
            current_layer.set_outline_color(Color::Rgb(Rgb::new(0.84, 0.87, 0.91, None)));
            draw_line(&current_layer, margin_x, y, page_w - margin_x, y, 0.35);
        }
    }

    // Signature block
    let sig_block_h = 34.0f32;
    if y - sig_block_h < 12.0 {
        let (next_page, next_layer) = doc.add_page(Mm(page_w), Mm(page_h), "Layer 1");
        current_layer = doc.get_page(next_page).get_layer(next_layer);
        y = page_h - 20.0;
    } else {
        y -= 8.0;
    }

    let sig_x = page_w - margin_x - 75.0;
    let city = if opd.city.trim().is_empty() {
        "Tempat".to_string()
    } else {
        opd.city.trim().to_string()
    };
    let date_str = format_indonesian_date(&today_iso());

    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.12, 0.16, None)));
    current_layer.use_text(
        sanitize_pdf_text(&format!("{}, {}", city, date_str)),
        8.5,
        Mm(sig_x),
        Mm(y),
        &font_reg,
    );
    current_layer.use_text(
        sanitize_pdf_text(&opd.signer_title),
        8.5,
        Mm(sig_x),
        Mm(y - 4.5),
        &font_reg,
    );

    let signer_name = if opd.signer_name.trim().is_empty() {
        "( ........................................ )"
    } else {
        opd.signer_name.trim()
    };
    current_layer.use_text(
        sanitize_pdf_text(signer_name),
        8.8,
        Mm(sig_x),
        Mm(y - 21.0),
        &font_bold,
    );
    if !opd.signer_nip.trim().is_empty() {
        current_layer.use_text(
            sanitize_pdf_text(&format!("NIP. {}", opd.signer_nip.trim())),
            8.2,
            Mm(sig_x),
            Mm(y - 25.2),
            &font_reg,
        );
    }

    let out_file = File::create(dest_path)
        .map_err(|e| AppError::Export(format!("Gagal membuat file PDF: {}", e)))?;
    doc.save(&mut BufWriter::new(out_file))
        .map_err(|e| AppError::Export(format!("Gagal menyimpan PDF: {}", e)))?;

    Ok(ExportResult {
        file_path: dest_path.to_string(),
        extra_paths: Vec::new(),
        format: "pdf".to_string(),
        row_count: report.total_rows,
    })
}

fn or_null(s: &str) -> &str {
    let t = s.trim();
    if t.is_empty() {
        "null"
    } else {
        t
    }
}

fn format_dd_mm_yy(iso: &str) -> String {
    let t = iso.trim();
    if t.is_empty() {
        return "null".to_string();
    }
    if let Ok(d) = chrono::NaiveDate::parse_from_str(t, "%Y-%m-%d") {
        d.format("%d/%m/%y").to_string()
    } else {
        t.to_string()
    }
}

fn format_thousands(val: i64) -> String {
    if val == 0 {
        return "-".to_string();
    }
    let neg = val < 0;
    let abs_str = val.abs().to_string();
    let mut out = String::new();
    for (idx, ch) in abs_str.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if neg {
        format!("-{}", formatted)
    } else {
        formatted
    }
}

pub fn export_bpk_to_xlsx(
    report: &crate::models::report::BpkLampiranReportData,
    opd: &OpdSettings,
    dest_path: &str,
) -> AppResult<ExportResult> {
    let mut workbook = Workbook::new();

    let title_fmt = Format::new().set_bold().set_font_size(12).set_align(FormatAlign::Center);
    let subtitle_fmt = Format::new().set_bold().set_font_size(11).set_align(FormatAlign::Center);
    let right_bold_fmt = Format::new().set_bold().set_font_size(10).set_align(FormatAlign::Right);
    let th_fmt = Format::new()
        .set_bold()
        .set_font_size(9)
        .set_border(FormatBorder::Thin)
        .set_background_color(XlsxColor::RGB(0xDCE6F2))
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter)
        .set_text_wrap();
    let th_num_fmt = Format::new()
        .set_bold()
        .set_font_size(8)
        .set_border(FormatBorder::Thin)
        .set_background_color(XlsxColor::RGB(0xE8EEF5))
        .set_align(FormatAlign::Center);
    let td_text = Format::new()
        .set_font_size(9)
        .set_border(FormatBorder::Thin)
        .set_text_wrap();
    let td_center = Format::new()
        .set_font_size(9)
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);
    let td_money = Format::new()
        .set_font_size(9)
        .set_border(FormatBorder::Thin)
        .set_num_format("#,##0");
    let total_label_fmt = Format::new()
        .set_bold()
        .set_font_size(10)
        .set_border(FormatBorder::Thin)
        .set_background_color(XlsxColor::RGB(0xFFF2CC))
        .set_align(FormatAlign::Center);
    let total_money_fmt = Format::new()
        .set_bold()
        .set_font_size(10)
        .set_border(FormatBorder::Thin)
        .set_background_color(XlsxColor::RGB(0xFFF2CC))
        .set_num_format("#,##0");

    // ================= SHEET 1: LAMPIRAN 8a (Luar Daerah) =================
    {
        let ws = workbook.add_worksheet();
        ws.set_name("LAMPIRAN 8a")
            .map_err(|e| AppError::Export(e.to_string()))?;

        ws.write_string_with_format(0, 43, "Lampiran 8a", &right_bold_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(
            1,
            0,
            1,
            45,
            &format!("Rekap Belanja Perjalanan Dinas Luar Daerah TA {}", report.year_label),
            &title_fmt,
        )
        .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(2, 0, 2, 45, &opd.opd_name, &subtitle_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;

        // Row 5-7 (0-indexed: 4-6) merged headers
        ws.merge_range(4, 0, 6, 0, "No", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(4, 1, 4, 6, "Surat Perintah Tugas", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(4, 7, 4, 13, "SPPD", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(4, 14, 4, 22, "Tanda Bukti/Kwitansi", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(4, 23, 4, 27, "Data Akomodasi/Penginapan", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(4, 28, 4, 45, "Data Transportasi", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;

        let mid_headers = [
            (1, "Nama Lengkap Tanpa Gelar"),
            (2, "NIP"),
            (3, "Jabatan"),
            (4, "Gol. Peg"),
            (5, "Dalam Rangka"),
            (6, "Bidang/ Unit"),
            (7, "No. SPPD"),
            (8, "Tanggal SPPD"),
            (9, "Daerah Tujuan"),
            (10, "Instansi Tujuan"),
            (13, "Lama Hari"),
            (14, "No. Tanda Bukti/ Kwitansi (TBK)"),
            (15, "Tanggal Bukti"),
            (16, "Jumlah Dibayarkan"),
            (23, "Nama Penginapan/Hotel"),
            (24, "Nomor Bill Hotel / Nomor Kuitansi / Folio Number"),
            (25, "Nomor Kamar"),
            (26, "Tanggal Check In"),
            (27, "Tanggal Check Out"),
        ];
        for (c, label) in mid_headers {
            ws.merge_range(5, c, 6, c, label, &th_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }
        ws.merge_range(5, 11, 5, 12, "Tanggal", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string_with_format(6, 11, "Brgkt", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string_with_format(6, 12, "Kmbli", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;

        ws.merge_range(5, 17, 5, 22, "Rincian Biaya", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        let rincian_8a = [
            "Uang Harian",
            "Biaya Transport Pesawat/Kapal/Bus",
            "Biaya Transport Taksi ke Bandara/ Pelabuhan",
            "Biaya Penginapan",
            "Uang Representasi",
            "Sewa Kendaraan",
        ];
        for (i, lbl) in rincian_8a.iter().enumerate() {
            ws.write_string_with_format(6, (17 + i) as u16, *lbl, &th_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }

        ws.merge_range(5, 28, 5, 36, "Berangkat", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(5, 37, 5, 45, "Kembali", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;

        let trans_cols = [
            "Nama Maskapai Pswt/ Kapal/Bus",
            "Nomor Tiket",
            "Nomor Flight",
            "Jam",
            "No. Tmpt Duduk",
            "Tanggal",
            "Asal",
            "Tujuan",
            "Harga",
        ];
        for (i, lbl) in trans_cols.iter().enumerate() {
            ws.write_string_with_format(6, (28 + i) as u16, *lbl, &th_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(6, (37 + i) as u16, *lbl, &th_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }

        for c in 0..46u16 {
            ws.write_number_with_format(7, c, (c + 1) as f64, &th_num_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }

        let start_row = 8u32;
        for (idx, r) in report.luar_daerah_rows.iter().enumerate() {
            let row = start_row + idx as u32;
            let excel_r = row + 1;
            ws.write_number_with_format(row, 0, r.no as f64, &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 1, or_null(&r.name_no_title), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 2, or_null(&r.nip), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 3, or_null(&r.position), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 4, or_null(&r.grade), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 5, or_null(&r.purpose), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 6, or_null(&r.department_name), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 7, or_null(&r.sppd_number), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 8, &format_dd_mm_yy(&r.sppd_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 9, or_null(&r.destination), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 10, or_null(&r.destination_institution), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 11, &format_dd_mm_yy(&r.departure_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 12, &format_dd_mm_yy(&r.return_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 13, r.duration_days as f64, &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 14, or_null(&r.tbk_number), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 15, &format_dd_mm_yy(&r.tbk_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_formula_with_format(
                row,
                16,
                format!("=SUM(R{}:W{})", excel_r, excel_r).as_str(),
                &td_money,
            )
            .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 17, r.daily_allowance as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 18, r.ticket_transport_cost as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 19, r.taxi_cost as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 20, r.lodging_cost as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 21, r.representation_cost as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 22, r.vehicle_rental_cost as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 23, or_null(&r.hotel_name), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 24, or_null(&r.hotel_bill_number), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 25, or_null(&r.hotel_room_number), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 26, &format_dd_mm_yy(&r.hotel_checkin_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 27, &format_dd_mm_yy(&r.hotel_checkout_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 28, or_null(&r.dep_carrier), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 29, or_null(&r.dep_ticket_number), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 30, or_null(&r.dep_flight_number), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 31, or_null(&r.dep_time), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 32, or_null(&r.dep_seat_number), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 33, &format_dd_mm_yy(&r.dep_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 34, or_null(&r.dep_origin), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 35, or_null(&r.dep_destination), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 36, r.dep_price as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 37, or_null(&r.ret_carrier), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 38, or_null(&r.ret_ticket_number), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 39, or_null(&r.ret_flight_number), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 40, or_null(&r.ret_time), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 41, or_null(&r.ret_seat_number), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 42, &format_dd_mm_yy(&r.ret_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 43, or_null(&r.ret_origin), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 44, or_null(&r.ret_destination), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 45, r.ret_price as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }

        let end_data_row = if report.luar_daerah_rows.is_empty() {
            start_row
        } else {
            start_row + report.luar_daerah_rows.len() as u32 - 1
        };
        let sum_row = start_row + report.luar_daerah_rows.len() as u32;
        let sum_excel = sum_row + 1;
        ws.merge_range(sum_row, 1, sum_row, 15, "Jumlah", &total_label_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        if report.luar_daerah_rows.is_empty() {
            ws.write_number_with_format(sum_row, 16, 0.0, &total_money_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
        } else {
            ws.write_formula_with_format(
                sum_row,
                16,
                format!("=SUM(Q9:Q{})", end_data_row + 1).as_str(),
                &total_money_fmt,
            )
            .map_err(|e| AppError::Export(e.to_string()))?;
        }

        let lra_row = sum_row + 2;
        let lra_excel = lra_row + 1;
        ws.write_string_with_format(
            lra_row,
            11,
            &format!("Realisasi Perjalanan Dinas Luar Daerah sesuai LRA TA {}", report.year_label),
            &td_text,
        )
        .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_number_with_format(lra_row, 16, report.lra_luar_daerah as f64, &td_money)
            .map_err(|e| AppError::Export(e.to_string()))?;

        let sel_row = lra_row + 1;
        ws.write_string_with_format(sel_row, 11, "Selisih", &total_label_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_formula_with_format(
            sel_row,
            16,
            format!("=Q{}-Q{}", lra_excel, sum_excel).as_str(),
            &total_money_fmt,
        )
        .map_err(|e| AppError::Export(e.to_string()))?;

        // Signature block
        let sig_row = sel_row + 3;
        let city = if opd.city.trim().is_empty() {
            "Tanjungpinang"
        } else {
            opd.city.trim()
        };
        ws.write_string(
            sig_row,
            37,
            format!("{}, {}", city, format_indonesian_date(&today_iso())),
        )
        .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string(sig_row + 1, 37, &opd.signer_title)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string(
            sig_row + 5,
            37,
            if opd.signer_name.trim().is_empty() {
                "( .................................... )"
            } else {
                opd.signer_name.trim()
            },
        )
        .map_err(|e| AppError::Export(e.to_string()))?;
        if !opd.signer_nip.trim().is_empty() {
            ws.write_string(sig_row + 6, 37, format!("NIP. {}", opd.signer_nip.trim()))
                .map_err(|e| AppError::Export(e.to_string()))?;
        }

        ws.set_column_width(0, 5).map_err(|e| AppError::Export(e.to_string()))?;
        ws.set_column_width(1, 24).map_err(|e| AppError::Export(e.to_string()))?;
        ws.set_column_width(2, 22).map_err(|e| AppError::Export(e.to_string()))?;
        ws.set_column_width(3, 24).map_err(|e| AppError::Export(e.to_string()))?;
        ws.set_column_width(5, 34).map_err(|e| AppError::Export(e.to_string()))?;
        for c in 6..46u16 {
            ws.set_column_width(c, 16)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }
    }

    // ================= SHEET 2: Lampiran 8b (Dalam Daerah) =================
    {
        let ws = workbook.add_worksheet();
        ws.set_name("Lampiran 8b")
            .map_err(|e| AppError::Export(e.to_string()))?;

        ws.write_string_with_format(0, 18, "Lampiran 8b", &right_bold_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(
            2,
            0,
            2,
            18,
            "Rekap Biaya Perjalanan Dinas Dalam Daerah",
            &title_fmt,
        )
        .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(
            3,
            0,
            3,
            18,
            &format!("{} TA {}", opd.opd_name, report.year_label),
            &subtitle_fmt,
        )
        .map_err(|e| AppError::Export(e.to_string()))?;

        // Row 6-9 (0-indexed: 5-8)
        let left_cols = [
            (0, "No"),
            (1, "Nama Lengkap Tanpa Gelar"),
            (2, "NIP"),
            (3, "Jabatan"),
            (4, "Gol. Peg"),
            (5, "Keperluan / Dalam Rangka"),
        ];
        for (c, lbl) in left_cols {
            ws.merge_range(5, c, 8, c, lbl, &th_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }
        ws.merge_range(5, 6, 6, 11, "SPPD", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(5, 12, 5, 18, "Tanda Bukti/Kwitansi", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;

        ws.merge_range(7, 6, 8, 6, "No. SPPD", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(7, 7, 8, 7, "Tanggal SPPD", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(7, 8, 8, 8, "Tempat Tujuan", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(7, 9, 7, 10, "Tanggal", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string_with_format(8, 9, "Berangkat", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string_with_format(8, 10, "Kembali", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(7, 11, 8, 11, "Lama Hari", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;

        ws.merge_range(6, 12, 8, 12, "No. Tanda Bukti/ Kwitansi (TBK)", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(6, 13, 8, 13, "Tanggal Bukti", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(6, 14, 8, 14, "Jumlah Dibayarkan", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(6, 15, 6, 18, "Rincian Biaya", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(7, 15, 7, 16, "Uang Harian", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string_with_format(8, 15, "Per Hari", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string_with_format(8, 16, "Total", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(7, 17, 8, 17, "Bantuan Transport", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.merge_range(7, 18, 8, 18, "Biaya Lain/ Kontribusi", &th_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;

        for c in 0..19u16 {
            if c == 14 {
                ws.write_string_with_format(9, c, "15=17+18+19", &th_num_fmt)
                    .map_err(|e| AppError::Export(e.to_string()))?;
            } else {
                ws.write_number_with_format(9, c, (c + 1) as f64, &th_num_fmt)
                    .map_err(|e| AppError::Export(e.to_string()))?;
            }
        }

        let start_row = 10u32;
        for (idx, r) in report.dalam_daerah_rows.iter().enumerate() {
            let row = start_row + idx as u32;
            let excel_r = row + 1;
            ws.write_number_with_format(row, 0, r.no as f64, &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 1, or_null(&r.name_no_title), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 2, or_null(&r.nip), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 3, or_null(&r.position), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 4, or_null(&r.grade), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 5, or_null(&r.purpose), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 6, or_null(&r.sppd_number), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 7, &format_dd_mm_yy(&r.sppd_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 8, or_null(&r.destination), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 9, &format_dd_mm_yy(&r.departure_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 10, &format_dd_mm_yy(&r.return_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 11, r.duration_days as f64, &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 12, or_null(&r.tbk_number), &td_text)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_string_with_format(row, 13, &format_dd_mm_yy(&r.tbk_date), &td_center)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_formula_with_format(
                row,
                14,
                format!("=Q{}+R{}+S{}", excel_r, excel_r, excel_r).as_str(),
                &td_money,
            )
            .map_err(|e| AppError::Export(e.to_string()))?;
            let per_day = if r.daily_allowance_per_day > 0 {
                r.daily_allowance_per_day
            } else if r.duration_days > 0 {
                r.daily_allowance / r.duration_days
            } else {
                0
            };
            ws.write_number_with_format(row, 15, per_day as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_formula_with_format(
                row,
                16,
                format!("=P{}*L{}", excel_r, excel_r).as_str(),
                &td_money,
            )
            .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 17, r.ticket_transport_cost as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
            ws.write_number_with_format(row, 18, r.other_cost as f64, &td_money)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }

        let end_data_row = if report.dalam_daerah_rows.is_empty() {
            start_row
        } else {
            start_row + report.dalam_daerah_rows.len() as u32 - 1
        };
        let sum_row = start_row + report.dalam_daerah_rows.len() as u32;
        let sum_excel = sum_row + 1;
        ws.merge_range(sum_row, 0, sum_row, 5, "Jumlah", &total_label_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        if report.dalam_daerah_rows.is_empty() {
            ws.write_number_with_format(sum_row, 14, 0.0, &total_money_fmt)
                .map_err(|e| AppError::Export(e.to_string()))?;
        } else {
            ws.write_formula_with_format(
                sum_row,
                14,
                format!("=SUM(O11:O{})", end_data_row + 1).as_str(),
                &total_money_fmt,
            )
            .map_err(|e| AppError::Export(e.to_string()))?;
        }

        let lra_row = sum_row + 2;
        let lra_excel = lra_row + 1;
        ws.write_string_with_format(
            lra_row,
            9,
            &format!("Realisasi Perjalanan Dinas Dalam Daerah sesuai LRA TA {}", report.year_label),
            &td_text,
        )
        .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_number_with_format(lra_row, 14, report.lra_dalam_daerah as f64, &td_money)
            .map_err(|e| AppError::Export(e.to_string()))?;

        let sel_row = lra_row + 1;
        ws.write_string_with_format(sel_row, 9, "Selisih", &total_label_fmt)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_formula_with_format(
            sel_row,
            14,
            format!("=O{}-O{}", lra_excel, sum_excel).as_str(),
            &total_money_fmt,
        )
        .map_err(|e| AppError::Export(e.to_string()))?;

        let sig_row = sel_row + 3;
        let city = if opd.city.trim().is_empty() {
            "Tanjungpinang"
        } else {
            opd.city.trim()
        };
        ws.write_string(
            sig_row,
            16,
            format!("{}, {}", city, format_indonesian_date(&today_iso())),
        )
        .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string(sig_row + 1, 16, &opd.signer_title)
            .map_err(|e| AppError::Export(e.to_string()))?;
        ws.write_string(
            sig_row + 5,
            16,
            if opd.signer_name.trim().is_empty() {
                "( .................................... )"
            } else {
                opd.signer_name.trim()
            },
        )
        .map_err(|e| AppError::Export(e.to_string()))?;
        if !opd.signer_nip.trim().is_empty() {
            ws.write_string(sig_row + 6, 16, format!("NIP. {}", opd.signer_nip.trim()))
                .map_err(|e| AppError::Export(e.to_string()))?;
        }

        ws.set_column_width(0, 5).map_err(|e| AppError::Export(e.to_string()))?;
        ws.set_column_width(1, 24).map_err(|e| AppError::Export(e.to_string()))?;
        ws.set_column_width(2, 22).map_err(|e| AppError::Export(e.to_string()))?;
        ws.set_column_width(3, 24).map_err(|e| AppError::Export(e.to_string()))?;
        ws.set_column_width(5, 34).map_err(|e| AppError::Export(e.to_string()))?;
        for c in 6..19u16 {
            ws.set_column_width(c, 16)
                .map_err(|e| AppError::Export(e.to_string()))?;
        }
    }

    workbook
        .save(dest_path)
        .map_err(|e| AppError::Export(format!("Gagal menyimpan file XLSX: {}", e)))?;

    Ok(ExportResult {
        file_path: dest_path.to_string(),
        extra_paths: Vec::new(),
        format: "xlsx".to_string(),
        row_count: report.luar_daerah_rows.len() + report.dalam_daerah_rows.len(),
    })
}

fn render_bpk_pdf_table(
    title: &str,
    lampiran_label: &str,
    period_label: &str,
    columns: &[&str],
    col_weights: &[f32],
    rows: &[Vec<String>],
    jumlah_label: &str,
    jumlah_val: i64,
    lra_label: &str,
    lra_val: i64,
    selisih_val: i64,
    opd: &OpdSettings,
    dest_path: &str,
    page_w: f32,
    page_h: f32,
    font_size: f32,
) -> AppResult<()> {
    let margin_x = 10.0f32;
    let usable_w = page_w - 2.0 * margin_x;

    let (doc, page1, layer1) = PdfDocument::new(
        &sanitize_pdf_text(title),
        Mm(page_w),
        Mm(page_h),
        "Layer 1",
    );
    let font_reg = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| AppError::Export(e.to_string()))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| AppError::Export(e.to_string()))?;

    let mut current_layer = doc.get_page(page1).get_layer(layer1);
    let mut y = page_h - 12.0;

    // Lampiran tag top right
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.48, 0.05, 0.12, None)));
    current_layer.use_text(lampiran_label, 9.5, Mm(page_w - margin_x - 24.0), Mm(y), &font_bold);

    let mut header_text_x = margin_x;
    if let Some(ref logo_path) = opd.logo_path {
        let p = Path::new(logo_path);
        if p.exists() {
            if let Ok(dyn_img) = image_crate::open(p) {
                let img = Image::from_dynamic_image(&dyn_img);
                let target_mm = 14.0f32;
                let w_px = dyn_img.width().max(1) as f32;
                let h_px = dyn_img.height().max(1) as f32;
                let px_to_mm = 25.4 / 300.0;
                let scale = target_mm / (h_px * px_to_mm);
                let rendered_w_mm = w_px * px_to_mm * scale;
                img.add_to_layer(
                    current_layer.clone(),
                    ImageTransform {
                        translate_x: Some(Mm(margin_x)),
                        translate_y: Some(Mm(page_h - 10.0 - target_mm)),
                        scale_x: Some(scale),
                        scale_y: Some(scale),
                        ..Default::default()
                    },
                );
                header_text_x = margin_x + rendered_w_mm + 4.0;
            }
        }
    }

    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.48, 0.05, 0.12, None)));
    current_layer.use_text(
        sanitize_pdf_text(&opd.opd_name),
        11.5,
        Mm(header_text_x),
        Mm(y - 2.0),
        &font_bold,
    );
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.12, 0.16, None)));
    current_layer.use_text(
        sanitize_pdf_text(title),
        10.5,
        Mm(header_text_x),
        Mm(y - 7.5),
        &font_bold,
    );
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.35, 0.4, 0.46, None)));
    current_layer.use_text(
        sanitize_pdf_text(&format!(
            "Periode: {}   |   Dicetak: {}",
            period_label,
            format_indonesian_date(&today_iso())
        )),
        8.0,
        Mm(header_text_x),
        Mm(y - 12.0),
        &font_reg,
    );

    y -= 17.0;
    current_layer.set_outline_color(Color::Rgb(Rgb::new(0.48, 0.05, 0.12, None)));
    draw_line(&current_layer, margin_x, y, page_w - margin_x, y, 1.0);
    y -= 5.0;

    let total_w: f32 = col_weights.iter().sum();
    let widths: Vec<f32> = col_weights.iter().map(|w| (w / total_w) * usable_w).collect();
    let char_factor = font_size * 0.21;

    let draw_header = |layer: &PdfLayerReference, top_y: f32| -> f32 {
        let wrapped_heads: Vec<Vec<String>> = columns
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let cw = widths[i];
                let max_ch = ((cw - 1.2) / char_factor).floor().max(2.0) as usize;
                wrap_text(c, max_ch)
            })
            .collect();
        let max_lines = wrapped_heads.iter().map(|v| v.len()).max().unwrap_or(1);
        let line_h = font_size * 0.48;
        let header_h = (max_lines as f32 * line_h) + 3.0;

        layer.set_outline_color(Color::Rgb(Rgb::new(0.48, 0.05, 0.12, None)));
        draw_line(layer, margin_x, top_y, page_w - margin_x, top_y, 0.7);
        draw_line(layer, margin_x, top_y - header_h, page_w - margin_x, top_y - header_h, 0.7);
        layer.set_fill_color(Color::Rgb(Rgb::new(0.48, 0.05, 0.12, None)));

        let mut x = margin_x;
        for (i, lines) in wrapped_heads.iter().enumerate() {
            for (li, t) in lines.iter().enumerate() {
                layer.use_text(t, font_size, Mm(x + 0.6), Mm(top_y - 3.2 - (li as f32 * line_h)), &font_bold);
            }
            x += widths[i];
        }
        top_y - header_h
    };

    y = draw_header(&current_layer, y);
    let line_h = font_size * 0.48;
    let bottom_limit = 16.0f32;

    if rows.is_empty() {
        current_layer.set_fill_color(Color::Rgb(Rgb::new(0.4, 0.45, 0.5, None)));
        current_layer.use_text("NIHIL — Tidak ada data pada periode ini.", 9.0, Mm(margin_x + 2.0), Mm(y - 7.0), &font_reg);
        y -= 12.0;
    } else {
        for row in rows {
            let mut wrapped_cells: Vec<Vec<String>> = Vec::with_capacity(columns.len());
            let mut max_lines = 1usize;
            for (i, val) in row.iter().enumerate() {
                let cw = widths[i];
                let max_ch = ((cw - 1.2) / char_factor).floor().max(2.0) as usize;
                let lines = wrap_text(val, max_ch);
                if lines.len() > max_lines {
                    max_lines = lines.len();
                }
                wrapped_cells.push(lines);
            }
            let row_h = (max_lines as f32 * line_h) + 2.4;

            if y - row_h < bottom_limit {
                let (next_page, next_layer) = doc.add_page(Mm(page_w), Mm(page_h), "Layer 1");
                current_layer = doc.get_page(next_page).get_layer(next_layer);
                y = page_h - 14.0;
                y = draw_header(&current_layer, y);
            }

            current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.12, 0.16, None)));
            let mut x = margin_x;
            for (i, lines) in wrapped_cells.iter().enumerate() {
                for (li, t) in lines.iter().enumerate() {
                    current_layer.use_text(
                        t,
                        font_size,
                        Mm(x + 0.6),
                        Mm(y - 2.8 - (li as f32 * line_h)),
                        &font_reg,
                    );
                }
                x += widths[i];
            }
            y -= row_h;
            current_layer.set_outline_color(Color::Rgb(Rgb::new(0.84, 0.87, 0.91, None)));
            draw_line(&current_layer, margin_x, y, page_w - margin_x, y, 0.25);
        }
    }

    // Summary & Signature
    if y - 48.0 < 12.0 {
        let (next_page, next_layer) = doc.add_page(Mm(page_w), Mm(page_h), "Layer 1");
        current_layer = doc.get_page(next_page).get_layer(next_layer);
        y = page_h - 18.0;
    } else {
        y -= 6.0;
    }

    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.12, 0.16, None)));
    current_layer.use_text(
        sanitize_pdf_text(&format!("{}: Rp {}", jumlah_label, format_thousands(jumlah_val))),
        8.5,
        Mm(margin_x),
        Mm(y),
        &font_bold,
    );
    current_layer.use_text(
        sanitize_pdf_text(&format!("{}: Rp {}", lra_label, format_thousands(lra_val))),
        8.5,
        Mm(margin_x),
        Mm(y - 4.5),
        &font_reg,
    );
    current_layer.use_text(
        sanitize_pdf_text(&format!("Selisih: Rp {}", format_thousands(selisih_val))),
        8.5,
        Mm(margin_x),
        Mm(y - 9.0),
        &font_bold,
    );

    let sig_x = page_w - margin_x - 80.0;
    let city = if opd.city.trim().is_empty() {
        "Tanjungpinang"
    } else {
        opd.city.trim()
    };
    current_layer.use_text(
        sanitize_pdf_text(&format!("{}, {}", city, format_indonesian_date(&today_iso()))),
        8.5,
        Mm(sig_x),
        Mm(y),
        &font_reg,
    );
    current_layer.use_text(
        sanitize_pdf_text(&opd.signer_title),
        8.5,
        Mm(sig_x),
        Mm(y - 4.5),
        &font_reg,
    );
    current_layer.use_text(
        sanitize_pdf_text(if opd.signer_name.trim().is_empty() {
            "( ........................................ )"
        } else {
            opd.signer_name.trim()
        }),
        8.8,
        Mm(sig_x),
        Mm(y - 21.0),
        &font_bold,
    );
    if !opd.signer_nip.trim().is_empty() {
        current_layer.use_text(
            sanitize_pdf_text(&format!("NIP. {}", opd.signer_nip.trim())),
            8.2,
            Mm(sig_x),
            Mm(y - 25.2),
            &font_reg,
        );
    }

    let out_file = File::create(dest_path)
        .map_err(|e| AppError::Export(format!("Gagal membuat file PDF: {}", e)))?;
    doc.save(&mut BufWriter::new(out_file))
        .map_err(|e| AppError::Export(format!("Gagal menyimpan PDF: {}", e)))?;
    Ok(())
}

pub fn export_bpk_to_pdfs(
    report: &crate::models::report::BpkLampiranReportData,
    opd: &OpdSettings,
    dest_path: &str,
) -> AppResult<ExportResult> {
    let p = Path::new(dest_path);
    let parent = p.parent().unwrap_or_else(|| Path::new("."));
    let stem = p
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("rekap_perjalanan_dinas");

    let path_8a = parent
        .join(format!("{}_Lampiran_8a_Luar_Daerah.pdf", stem))
        .to_string_lossy()
        .to_string();
    let path_8b = parent
        .join(format!("{}_Lampiran_8b_Dalam_Daerah.pdf", stem))
        .to_string_lossy()
        .to_string();

    // Lampiran 8a (46 columns on A3 Landscape 420 x 297 mm)
    let cols_8a = [
        "No", "Nama Lengkap Tanpa Gelar", "NIP", "Jabatan", "Gol", "Dalam Rangka", "Bidang",
        "No. SPPD", "Tgl SPPD", "Daerah Tujuan", "Instansi Tujuan", "Brgkt", "Kmbli", "Hari",
        "No. TBK", "Tgl Bukti", "Jumlah Dibayar", "Uang Harian", "Transport Pswt/Kpl", "Taksi",
        "Penginapan", "Representasi", "Sewa Kend.", "Hotel", "No. Bill Hotel", "Kamar",
        "Check In", "Check Out", "Maskapai Brgkt", "No. Tiket Brgkt", "Flight Brgkt", "Jam Brgkt",
        "Kursi Brgkt", "Tgl Brgkt", "Asal Brgkt", "Tujuan Brgkt", "Harga Brgkt",
        "Maskapai Kmbli", "No. Tiket Kmbli", "Flight Kmbli", "Jam Kmbli", "Kursi Kmbli",
        "Tgl Kmbli", "Asal Kmbli", "Tujuan Kmbli", "Harga Kmbli",
    ];
    let weights_8a = [
        3.0, 11.0, 10.0, 9.0, 4.0, 14.0, 8.0,
        9.0, 6.0, 7.0, 9.0, 6.0, 6.0, 4.0,
        6.0, 6.0, 8.0, 7.0, 7.5, 6.5,
        7.5, 6.5, 6.5, 8.5, 7.5, 4.5,
        6.0, 6.0, 7.5, 7.5, 5.5, 4.5,
        4.5, 6.0, 6.0, 6.0, 7.0,
        7.5, 7.5, 5.5, 4.5, 4.5,
        6.0, 6.0, 6.0, 7.0,
    ];
    let rows_8a: Vec<Vec<String>> = report
        .luar_daerah_rows
        .iter()
        .map(|r| {
            vec![
                r.no.to_string(),
                or_null(&r.name_no_title).to_string(),
                or_null(&r.nip).to_string(),
                or_null(&r.position).to_string(),
                or_null(&r.grade).to_string(),
                or_null(&r.purpose).to_string(),
                or_null(&r.department_name).to_string(),
                or_null(&r.sppd_number).to_string(),
                format_dd_mm_yy(&r.sppd_date),
                or_null(&r.destination).to_string(),
                or_null(&r.destination_institution).to_string(),
                format_dd_mm_yy(&r.departure_date),
                format_dd_mm_yy(&r.return_date),
                r.duration_days.to_string(),
                or_null(&r.tbk_number).to_string(),
                format_dd_mm_yy(&r.tbk_date),
                format_thousands(r.total_paid),
                format_thousands(r.daily_allowance),
                format_thousands(r.ticket_transport_cost),
                format_thousands(r.taxi_cost),
                format_thousands(r.lodging_cost),
                format_thousands(r.representation_cost),
                format_thousands(r.vehicle_rental_cost),
                or_null(&r.hotel_name).to_string(),
                or_null(&r.hotel_bill_number).to_string(),
                or_null(&r.hotel_room_number).to_string(),
                format_dd_mm_yy(&r.hotel_checkin_date),
                format_dd_mm_yy(&r.hotel_checkout_date),
                or_null(&r.dep_carrier).to_string(),
                or_null(&r.dep_ticket_number).to_string(),
                or_null(&r.dep_flight_number).to_string(),
                or_null(&r.dep_time).to_string(),
                or_null(&r.dep_seat_number).to_string(),
                format_dd_mm_yy(&r.dep_date),
                or_null(&r.dep_origin).to_string(),
                or_null(&r.dep_destination).to_string(),
                format_thousands(r.dep_price),
                or_null(&r.ret_carrier).to_string(),
                or_null(&r.ret_ticket_number).to_string(),
                or_null(&r.ret_flight_number).to_string(),
                or_null(&r.ret_time).to_string(),
                or_null(&r.ret_seat_number).to_string(),
                format_dd_mm_yy(&r.ret_date),
                or_null(&r.ret_origin).to_string(),
                or_null(&r.ret_destination).to_string(),
                format_thousands(r.ret_price),
            ]
        })
        .collect();

    render_bpk_pdf_table(
        &format!("Rekap Belanja Perjalanan Dinas Luar Daerah TA {}", report.year_label),
        "Lampiran 8a",
        &report.period_label,
        &cols_8a,
        &weights_8a,
        &rows_8a,
        "Jumlah Rekap Belanja Perjalanan Dinas Luar Daerah",
        report.luar_daerah_total,
        &format!("Realisasi Perjalanan Dinas Luar Daerah sesuai LRA TA {}", report.year_label),
        report.lra_luar_daerah,
        report.selisih_luar_daerah,
        opd,
        &path_8a,
        420.0,
        297.0,
        4.8,
    )?;

    // Lampiran 8b (19 columns on A4 Landscape 297 x 210 mm)
    let cols_8b = [
        "No", "Nama Lengkap Tanpa Gelar", "NIP", "Jabatan", "Gol",
        "Keperluan / Dalam Rangka", "No. SPPD", "Tgl SPPD", "Tempat Tujuan",
        "Berangkat", "Kembali", "Hari", "No. TBK", "Tgl Bukti", "Jumlah Dibayarkan",
        "UH Per Hari", "UH Total", "Bantuan Transport", "Biaya Lain",
    ];
    let weights_8b = [
        3.5, 13.0, 11.5, 10.5, 4.5,
        16.0, 10.5, 7.0, 11.0,
        7.0, 7.0, 4.5, 7.5, 7.0, 9.5,
        8.0, 8.5, 8.5, 8.0,
    ];
    let rows_8b: Vec<Vec<String>> = report
        .dalam_daerah_rows
        .iter()
        .map(|r| {
            let per_day = if r.daily_allowance_per_day > 0 {
                r.daily_allowance_per_day
            } else if r.duration_days > 0 {
                r.daily_allowance / r.duration_days
            } else {
                0
            };
            vec![
                r.no.to_string(),
                or_null(&r.name_no_title).to_string(),
                or_null(&r.nip).to_string(),
                or_null(&r.position).to_string(),
                or_null(&r.grade).to_string(),
                or_null(&r.purpose).to_string(),
                or_null(&r.sppd_number).to_string(),
                format_dd_mm_yy(&r.sppd_date),
                or_null(&r.destination).to_string(),
                format_dd_mm_yy(&r.departure_date),
                format_dd_mm_yy(&r.return_date),
                r.duration_days.to_string(),
                or_null(&r.tbk_number).to_string(),
                format_dd_mm_yy(&r.tbk_date),
                format_thousands(r.total_paid),
                format_thousands(per_day),
                format_thousands(r.daily_allowance),
                format_thousands(r.ticket_transport_cost),
                format_thousands(r.other_cost),
            ]
        })
        .collect();

    render_bpk_pdf_table(
        &format!("Rekap Biaya Perjalanan Dinas Dalam Daerah TA {}", report.year_label),
        "Lampiran 8b",
        &report.period_label,
        &cols_8b,
        &weights_8b,
        &rows_8b,
        "Jumlah Rekap Biaya Perjalanan Dinas Dalam Daerah",
        report.dalam_daerah_total,
        &format!("Realisasi Perjalanan Dinas Dalam Daerah sesuai LRA TA {}", report.year_label),
        report.lra_dalam_daerah,
        report.selisih_dalam_daerah,
        opd,
        &path_8b,
        297.0,
        210.0,
        6.2,
    )?;

    Ok(ExportResult {
        file_path: path_8a.clone(),
        extra_paths: vec![path_8a, path_8b],
        format: "pdf".to_string(),
        row_count: report.luar_daerah_rows.len() + report.dalam_daerah_rows.len(),
    })
}
