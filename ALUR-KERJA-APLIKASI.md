# Alur Kerja Aplikasi SAIL-SPPD BKAD

Dokumen ini menjelaskan alur kerja operasional dan teknis aplikasi desktop **SAIL-SPPD BKAD** (*Sistem Arsip & Informasi Laporan SPPD*) yang berjalan secara **standalone dan offline** di Windows 11 64-bit menggunakan **Tauri 2 + Rust + SQLite + Vue 3**.

---

## 1. Arsitektur & Alur Komunikasi Data

Aplikasi tidak menggunakan server web atau koneksi internet. Seluruh interaksi pengguna di antarmuka Vue 3 dikirim ke backend Rust melalui **Tauri IPC Commands** (`invoke`), diproses dan divalidasi oleh backend, lalu disimpan ke database SQLite lokal.

```text
[Operator / Admin]
        |
        v
[Antarmuka Vue 3 + TypeScript]  (src/pages/* -> src/services/api.ts)
        |
        | Tauri IPC Commands (invoke)
        v
[Backend Rust]
  ├── commands/*       (Validasi sesi login & orkestrasi request)
  ├── repositories/*   (Query SQL terstruktur & aturan bisnis)
  ├── services/*       (Impor Excel, Ekspor XLSX/PDF/CSV, Backup/Restore)
  └── utils/*          (Hash Argon2id, parser tanggal & durasi inklusif)
        |
        | SQLite (WAL + Foreign Keys ON)
        v
[%APPDATA%\SAIL-SPPD-BKAD\database\sail_sppd.sqlite]
```

### Direktori Data Pengguna

Saat aplikasi dijalankan pertama kali (`setup` di `src-tauri/src/lib.rs`), sistem otomatis membuat struktur folder di `%APPDATA%\SAIL-SPPD-BKAD\`:

| Subfolder | Fungsi |
|---|---|
| `database\sail_sppd.sqlite` | Database utama SQLite |
| `backups\` | Penyimpanan file backup SQLite dan snapshot pengaman `pre_restore_*.sqlite` |
| `exports\` | Folder default/pendukung hasil ekspor |
| `imports\` | Penyimpanan laporan error CSV (`import_errors_*.csv`) jika impor gagal validasi |
| `logs\` | Direktori log operasional |
| `config\` | Penyimpanan logo OPD (`opd_logo.png` / `.jpg`) |

---

## 2. Alur Startup, Inisialisasi Database & Autentikasi

```text
Buka Aplikasi SAIL-SPPD BKAD
        |
        v
Inisialisasi folder %APPDATA%\SAIL-SPPD-BKAD\
        |
        v
Jalankan migrasi SQLite (001_initial_schema)
  ├── Jika baru pertama kali:
  │     ├── Buat 8 tabel utama & indeks
  │     ├── Seed operator default: admin / admin123 (Argon2id hash)
  │     └── Seed pengaturan awal OPD BKAD
  └── Jika sudah ada: gunakan database existing (data aman saat update)
        |
        v
Router Guard (src/router/index.ts) cek get_current_user
        |
        ├── Belum login ----> Halaman Login (/login)
        │                       |
        │                       v
        │                    Input username & password
        │                       |
        │                       v
        │                    Command `login` verifikasi Argon2id
        │                       ├── Gagal -> Pesan error
        │                       └── Berhasil -> Catat activity_logs ('LOGIN') -> Masuk Dashboard (/)
        │
        └── Sudah login ----> Langsung ke Dashboard (/)
```

---

## 3. Peta Navigasi & Modul Aplikasi

| Menu Sidebar | Route | File Halaman | Fungsi Utama |
|---|---|---|---|
| **Dashboard** | `/` | `DashboardPage.vue` | Ringkasan KPI, filter per pegawai & tahun, grafik bulanan, perbandingan dalam/luar daerah, rekap per pegawai |
| **Surat Tugas** | `/trips` | `TripsPage.vue` | Pencatatan, filter pegawai/jenis/bidang/tahun, edit, deteksi tumpang tindih, soft delete & pemulihan |
| **Pegawai** | `/employees` | `EmployeesPage.vue` | Master pegawai, status aktif/nonaktif, jumlah Dinas Dalam & Dinas Luar, riwayat perjalanan |
| **Bidang** | `/departments` | `DepartmentsPage.vue` | Master bidang/unit kerja OPD dan jumlah pegawai per bidang |
| **Laporan & Ekspor** | `/reports` | `ReportsPage.vue` | 9 jenis laporan, filter lintas dimensi, pratinjau tabel + total dalam/luar, ekspor XLSX/PDF/CSV |
| **Impor Excel** | `/imports` | `ImportsPage.vue` | Unduh template standar, baca file Excel lama, pemetaan kolom, validasi, resolusi nama ambigu, impor transaksi |
| **Pengaturan & Backup** | `/settings` | `SettingsPage.vue` | Identitas OPD & pejabat TTD, unggah logo, profil/password operator, backup & restore DB, log aktivitas |

---

## 4. Alur Kerja Tiap Modul

### 4.1 Pengaturan Awal OPD & Akun Operator (`/settings`)

Disarankan dilakukan sebelum mencetak laporan resmi:
1. Buka **Pengaturan & Backup** → tab **Identitas OPD & Penandatangan**.
2. Isi Nama OPD, Singkatan, Kota (untuk tempat penandatanganan PDF), Alamat, Telepon, Email, serta Jabatan, Nama, dan NIP Pejabat Penandatangan.
3. Unggah **Logo OPD** (`.png` / `.jpg`) — logo otomatis disalin ke folder `config\` dan tampil di sidebar serta kop laporan PDF.
4. Buka tab **Akun Operator** untuk mengganti password default (`admin123`) menggunakan command `change_password`.

---

### 4.2 Pengelolaan Master Bidang & Pegawai (`/departments` & `/employees`)

```text
[1] Tambah Master Bidang (/departments)
        |
        v
[2] Tambah Master Pegawai (/employees)
      ├── NIP (opsional, divalidasi unik jika diisi)
      ├── Nama lengkap (wajib)
      ├── Jabatan, Pangkat, Golongan, Bidang
      └── Status: Aktif / Nonaktif
              |
              ├── Aktif    -> Dapat dipilih sebagai peserta surat tugas baru
              └── Nonaktif -> Ditolak pada surat tugas baru,
                              tetapi riwayat surat tugas lama tetap tersimpan & tampil
```

- Pada tabel **Master Pegawai**, setiap baris langsung menampilkan kolom **Dalam Daerah**, **Luar Daerah**, dan **Total ST** dari surat tugas aktif (`deleted_at IS NULL`).
- Klik ikon **Riwayat Perjalanan** untuk melihat daftar lengkap surat tugas yang pernah diikuti pegawai tersebut beserta ringkasan Dalam Daerah vs Luar Daerah.

---

### 4.3 Pencatatan Surat Tugas & Peserta (`/trips`)

```text
Klik "Catat Surat Tugas"
        |
        v
Isi metadata surat tugas:
  - Nomor Surat Tugas (unik, tidak boleh duplikat)
  - Tanggal Surat Tugas
  - Jenis Perjalanan: Dalam Daerah / Luar Daerah
  - Tujuan & Maksud/Keperluan
  - Tanggal Berangkat & Tanggal Kembali
        |
        v
Pilih >= 1 Pegawai Aktif sebagai Peserta
        |
        v
Sistem otomatis mengecek `check_trip_overlaps`
  └── Jika ada peserta yang tanggalnya bentrok dengan ST lain:
        Tampilkan kotak Peringatan Jadwal Tumpang Tindih
        (peringatan bersifat informatif, operator tetap bisa menyimpan jika memang ditugaskan)
        |
        v
Klik "Simpan Surat Tugas" (`create_trip` / `update_trip`)
        |
        v
Backend validasi & jalankan transaksi SQLite:
  1. Pastikan nomor surat tugas belum dipakai
  2. Pastikan tanggal kembali >= tanggal berangkat
  3. Hitung durasi inklusif: (tanggal_kembali - tanggal_berangkat) + 1
  4. Pastikan minimal 1 peserta, tidak duplikat, dan berstatus aktif
  5. Simpan ke `official_trips` & `trip_participants`
  6. Catat ke `activity_logs`
```

#### Penghapusan & Pemulihan Surat Tugas
- Menghapus surat tugas menggunakan mekanisme **soft delete** (`deleted_at` diisi timestamp).
- Surat tugas yang terhapus otomatis **dikeluarkan dari seluruh statistik Dashboard, Pegawai, dan Laporan**.
- Operator dapat mencentang **Tampilkan yang dihapus** pada halaman Surat Tugas untuk melihat arsip terhapus dan memulihkannya kembali (`restore_deleted_trip`).

---

### 4.4 Pemantauan Dashboard (`/`)

1. Operator memilih **Tahun** dan opsional **Filter Pegawai** (Semua Pegawai atau pegawai tertentu).
2. Backend (`get_dashboard_summary`) menghitung seluruh metrik hanya dari surat tugas aktif (`deleted_at IS NULL`):
   - **4 Kartu KPI**: Pegawai Aktif, Total Surat Tugas (atau Total Perjalanan Pegawai), Dalam Daerah (tahun dipilih), dan Luar Daerah (tahun dipilih).
   - **Grafik Bulanan** (`MonthlyTripsChart`): Batang bertumpuk per bulan (Jan–Des) untuk Dalam Daerah vs Luar Daerah.
   - **Grafik Perbandingan** (`TripTypeDoughnutChart`): Proporsi Dalam Daerah vs Luar Daerah.
   - **Rekap Total Perjalanan Dinas per Pegawai**: Tabel lengkap berisi jumlah perjalanan **Dalam Daerah**, **Luar Daerah**, dan **Total Perjalanan** per pegawai.
   - **10 Pegawai Terbanyak**, **Statistik per Bidang**, dan **Daftar Surat Tugas Terbaru**.

---

### 4.5 Alur Impor Data Excel (`/imports`)

Mendukung dua sumber data: **Template Standar Aplikasi** dan **File Excel Lama OPD** (via pemetaan kolom).

```text
[1] Pilih Jenis Data Impor:
      - "Surat Tugas & Peserta" atau "Master Pegawai"
      (Opsional: klik "Unduh Template" untuk membuat file .xlsx contoh)
        |
        v
[2] Pilih File Excel (.xlsx / .xls / .ods) -> `inspect_excel`
        |
        v
[3] Pilih Sheet -> `preview_excel_sheet`
      (Sistem otomatis membaca header & mencoba mencocokkan kolom awal)
        |
        v
[4] Sesuaikan Pemetaan Kolom (Column Mapping)
        |
        v
[5] Klik "Validasi & Preview Impor" -> `preview_import`
      ├── Cek kelengkapan kolom wajib & format tanggal (YYYY-MM-DD / DD/MM/YYYY / serial Excel)
      ├── Untuk Surat Tugas:
      │     ├── Nomor ST yang sudah ada di DB ditolak sebagai duplikat
      │     ├── Pencocokan pegawai: cek NIP terlebih dahulu, lalu Nama
      │     ├── Jika Nama cocok > 1 pegawai -> Tandai "Ambigu"
      │     └── Baris-baris dengan Nomor ST sama dikelompokkan jadi 1 ST multi-peserta
      │
      ├── Ada Ambigu? -> Operator pilih pegawai yang dimaksud pada dropdown konfirmasi -> Validasi ulang
      ├── Ada Error?  -> Tampilkan daftar baris error (tidak dapat lanjut sebelum diperbaiki)
      └── Semua Valid -> Aktifkan tombol "Konfirmasi & Proses Impor"
        |
        v
[6] Klik "Konfirmasi & Proses Impor" -> `commit_import`
      └── Dijalankan dalam 1 transaksi SQLite atomik:
            jika gagal di tengah jalan, seluruh perubahan di-rollback.
            Jika gagal saat commit, laporan error CSV disimpan ke folder `imports\`.
```

---

### 4.6 Alur Laporan & Ekspor (`/reports`)

1. Pilih salah satu dari **9 jenis laporan**:
   - *Rekap Perjalanan per Pegawai (Dalam & Luar Daerah)* (`employee_trip_count`)
   - *Riwayat Perjalanan per Pegawai* (`employee_history`)
   - *Seluruh Surat Tugas* (`all_trips`)
   - *Perjalanan Dalam Daerah* (`dalam_daerah`)
   - *Perjalanan Luar Daerah* (`luar_daerah`)
   - *Rekap per Bidang* (`department_recap`)
   - *Rekap Bulanan* (`monthly_recap`)
   - *Rekap Tahunan* (`yearly_recap`)
   - *Total Hari Perjalanan per Pegawai* (`employee_total_days`)
2. Atur filter sesuai kebutuhan: **Tahun**, **Jenis Perjalanan**, **Bidang**, **Pegawai**, dan **Rentang Tanggal** (`Dari Tanggal` s.d. `Sampai Tanggal`).
3. Pratinjau tabel langsung diperbarui beserta ringkasan total **Dalam Daerah**, **Luar Daerah**, dan **Total Perjalanan**.
4. Klik tombol ekspor (`export_report`):
   - **Ekspor XLSX**: Menghasilkan workbook Excel berformat tabel resmi.
   - **Ekspor PDF**: Menghasilkan dokumen PDF A4 Landscape lengkap dengan logo OPD, kop instansi, periode & tanggal cetak, tabel multi-halaman otomatis, serta blok tempat/tanggal dan nama/NIP pejabat penandatangan dari pengaturan OPD.
   - **Ekspor CSV**: Menghasilkan file CSV ber-UTF-8 BOM agar karakter rapi saat dibuka di Microsoft Excel.

---

### 4.7 Alur Backup & Restore Database (`/settings` → Tab Backup & Restore)

#### Backup
1. Klik **Backup Cepat ke Folder Aplikasi** (menyimpan ke `%APPDATA%\SAIL-SPPD-BKAD\backups\sail_sppd_backup_YYYYMMDD_HHMMSS.sqlite`) atau **Simpan ke Folder Eksternal...** (misalnya flashdisk/drive lain).
2. Backend menggunakan **SQLite Online Backup API** (`rusqlite::backup::Backup`) sehingga proses backup aman walaupun database sedang aktif digunakan.

#### Restore
```text
Pilih file backup (.sqlite / .db / .bak)
        |
        v
`validate_backup` dijalankan otomatis:
  ├── Cek apakah file SQLite valid
  ├── Jalankan `PRAGMA integrity_check`
  ├── Verifikasi keberadaan 6 tabel inti
  └── Tampilkan ringkasan isi backup (jumlah bidang, pegawai, surat tugas)
        |
        v
Konfirmasi operator (peringatan bahwa data aktif akan digantikan)
        |
        v
`restore_backup`:
  1. Buat backup pengaman otomatis dari DB saat ini -> `backups\pre_restore_YYYYMMDD_HHMMSS.sqlite`
  2. Salin isi file backup ke database aktif menggunakan SQLite Online Backup API
  3. Aktifkan kembali `PRAGMA foreign_keys = ON`
  4. Catat aksi `RESTORE_DB` ke `activity_logs`
```

---

## 5. Aturan Bisnis Inti yang Dijaga Backend

1. **Nomor surat tugas unik** dalam satu OPD (duplikat ditolak pada input manual maupun impor Excel).
2. **Minimal 1 peserta** per surat tugas dan **tidak boleh duplikat** pegawai pada surat tugas yang sama.
3. **Pegawai nonaktif** tidak dapat ditambahkan ke surat tugas baru, namun riwayat surat tugas terdahulu tetap dipertahankan.
4. **Tanggal kembali** tidak boleh lebih awal dari tanggal berangkat.
5. **Peringatan tumpang tindih** muncul otomatis jika pegawai memiliki perjalanan lain pada rentang tanggal yang beririsan.
6. **Soft delete** menjaga integritas historis sekaligus memastikan surat tugas yang dihapus tidak masuk hitungan statistik aktif.
7. **Audit aktivitas** (`activity_logs`) mencatat login, perubahan profil/password, perubahan pengaturan OPD, CRUD bidang/pegawai/surat tugas, impor, ekspor, backup, dan restore.
