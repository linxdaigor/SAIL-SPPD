# SAIL-SPPD BKAD
## Baseline Arsitektur dan Rencana Implementasi

**Versi:** 1.0  
**Platform target:** Windows 11 64-bit  
**Jenis aplikasi:** Desktop standalone, offline  
**Nama aplikasi:** SAIL-SPPD BKAD

---

## 1. Gambaran Umum

SAIL-SPPD BKAD adalah aplikasi desktop untuk membantu pengelolaan dan pemantauan data perjalanan dinas pada satu Organisasi Perangkat Daerah (OPD).

Aplikasi digunakan oleh satu admin/operator pada satu komputer. Seluruh data disimpan secara lokal menggunakan SQLite sehingga aplikasi dapat digunakan tanpa koneksi internet.

Fungsi utama aplikasi:

1. Mengelola data pegawai dan bidang.
2. Mencatat surat tugas/perjalanan dinas.
3. Mengelola pegawai yang mengikuti setiap surat tugas.
4. Menghitung jumlah surat tugas yang diikuti setiap pegawai.
5. Menampilkan ringkasan dan statistik perjalanan dinas.
6. Mengimpor data dari Excel.
7. Mengekspor laporan ke Excel, PDF, dan CSV.
8. Melakukan backup dan restore database.

## 2. Keputusan dan Batasan Proyek

| Aspek | Keputusan |
|---|---|
| Nama aplikasi | SAIL-SPPD BKAD |
| Platform | Windows 11 64-bit |
| Bentuk aplikasi | Desktop standalone |
| Pengguna | Satu admin/operator |
| Cakupan | Satu OPD |
| Koneksi internet | Tidak diperlukan untuk operasional |
| Penyimpanan data | SQLite lokal |
| Input data | Manual dan impor Excel |
| Jenis perjalanan | Dalam daerah dan luar daerah |
| Dasar penghitungan pegawai | Jumlah surat tugas yang diikuti |
| Format ekspor | XLSX, PDF, CSV |
| Distribusi utama | Installer `.exe` |

Aplikasi tidak memerlukan server web, hosting, atau layanan cloud untuk operasional normal.

## 3. Arsitektur Teknologi

### 3.1 Stack teknologi

| Lapisan | Teknologi | Tanggung jawab |
|---|---|---|
| Desktop runtime | Tauri 2 | Membungkus aplikasi menjadi aplikasi desktop |
| Backend | Rust | Logika bisnis, validasi, database, impor, ekspor |
| Frontend | Vue 3 + TypeScript | Antarmuka pengguna |
| Build frontend | Vite | Kompilasi aset frontend |
| Styling | Tailwind CSS | Tampilan antarmuka |
| Database | SQLite | Penyimpanan data lokal |
| Baca Excel | Calamine | Membaca file XLSX/XLS yang didukung |
| Tulis Excel | rust_xlsxwriter | Membuat laporan Excel |
| PDF | printpdf | Membuat laporan PDF |
| Grafik | Chart.js | Visualisasi statistik |

### 3.2 Pola komunikasi

Frontend Vue berkomunikasi dengan backend Rust melalui Tauri IPC Commands.

```text
+-------------------------------+
|       Vue 3 + TypeScript      |
|                               |
| Dashboard / Pegawai / SPPD    |
| Import / Laporan / Pengaturan |
+---------------+---------------+
                |
                | Tauri IPC Commands
                |
+---------------v---------------+
|           Rust Backend        |
|                               |
| Commands                      |
| Services                      |
| Repositories                  |
| Validation                    |
| Import / Export / Backup      |
+---------------+---------------+
                |
                | SQL
                |
+---------------v---------------+
|          SQLite Database      |
|       sail_sppd.sqlite        |
+-------------------------------+
```

Tidak diperlukan REST API atau HTTP server lokal. Seluruh operasi data dilakukan oleh backend Rust.

### 3.3 Prinsip arsitektur

- Operasional aplikasi harus tetap berjalan tanpa internet.
- Seluruh aset frontend harus dibundel secara lokal.
- Jangan menggunakan CDN untuk JavaScript, CSS, ikon, atau font.
- Frontend tidak mengakses file database secara langsung.
- Akses database hanya dilakukan melalui backend Rust.
- Gunakan transaksi database untuk operasi multi-tabel.
- Gunakan migration untuk perubahan struktur database.
- Simpan database di direktori data pengguna, bukan di folder instalasi.

## 4. Struktur Direktori Proyek

```text
sail-sppd-bkad/
├── public/
├── src/
│   ├── assets/
│   ├── components/
│   │   ├── ui/
│   │   ├── tables/
│   │   └── forms/
│   ├── layouts/
│   │   └── AppLayout.vue
│   ├── pages/
│   │   ├── Dashboard/
│   │   ├── Employees/
│   │   ├── Departments/
│   │   ├── Trips/
│   │   ├── Reports/
│   │   ├── Imports/
│   │   └── Settings/
│   ├── composables/
│   ├── services/
│   ├── types/
│   ├── router/
│   └── main.ts
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands/
│   │   │   ├── dashboard.rs
│   │   │   ├── employee.rs
│   │   │   ├── department.rs
│   │   │   ├── trip.rs
│   │   │   ├── report.rs
│   │   │   ├── import.rs
│   │   │   └── backup.rs
│   │   ├── database/
│   │   │   ├── connection.rs
│   │   │   ├── migrations.rs
│   │   │   └── schema.rs
│   │   ├── models/
│   │   ├── repositories/
│   │   ├── services/
│   │   └── utils/
│   ├── capabilities/
│   ├── icons/
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
├── package-lock.json
├── vite.config.ts
└── README.md
```

## 5. Rancangan Modul Aplikasi

### 5.1 Dashboard

Menampilkan ringkasan:

- Jumlah pegawai aktif.
- Jumlah surat tugas.
- Jumlah partisipasi pegawai dalam surat tugas.
- Total hari perjalanan pegawai.
- Jumlah perjalanan dinas tahun berjalan.
- Grafik perjalanan dinas per bulan.
- Perbandingan perjalanan dalam daerah dan luar daerah.
- Sepuluh pegawai dengan jumlah surat tugas terbanyak.
- Statistik berdasarkan bidang.
- Daftar surat tugas terbaru.

### 5.2 Master Pegawai

Data pegawai:

- NIP (opsional, unik jika diisi).
- Nama (wajib).
- Jabatan.
- Pangkat.
- Golongan.
- Bidang.
- Status aktif/nonaktif.

Pegawai nonaktif tidak dapat dipilih untuk surat tugas baru, tetapi tetap ditampilkan pada riwayat perjalanan sebelumnya.

### 5.3 Master Bidang

Data bidang:

- Nama bidang.
- Deskripsi.
- Status aktif/nonaktif.

### 5.4 Data Surat Tugas

Data surat tugas:

- Nomor surat tugas.
- Tanggal surat tugas.
- Jenis perjalanan: dalam daerah atau luar daerah.
- Tujuan.
- Maksud/keperluan.
- Tanggal berangkat.
- Tanggal kembali.
- Catatan.
- Daftar pegawai peserta.

Satu surat tugas dapat diikuti oleh beberapa pegawai.

### 5.5 Laporan

Jenis laporan:

- Seluruh surat tugas.
- Perjalanan dalam daerah.
- Perjalanan luar daerah.
- Riwayat perjalanan per pegawai.
- Rekap per bidang.
- Rekap bulanan.
- Rekap tahunan.
- Jumlah surat tugas per pegawai.
- Total hari perjalanan per pegawai.

Filter laporan dapat mencakup tahun, jenis perjalanan, pegawai, bidang, dan rentang tanggal.

## 6. Rancangan Database

Tabel utama:

| Tabel | Fungsi |
|---|---|
| `users` | Akun operator |
| `opd_settings` | Identitas OPD dan informasi penandatangan |
| `departments` | Data bidang |
| `employees` | Data pegawai |
| `official_trips` | Data surat tugas/perjalanan dinas |
| `trip_participants` | Relasi pegawai dengan surat tugas |
| `activity_logs` | Catatan aktivitas operator |

### 6.1 Relasi

```text
departments 1 ----- N employees

employees 1 ----- N trip_participants
official_trips 1 - N trip_participants

users 1 ---------- N official_trips
users 1 ---------- N activity_logs
```

### 6.2 Aturan penting database

- `official_trips.assignment_number` harus unik.
- `employees.nip` unik jika diisi.
- Kombinasi `trip_participants.official_trip_id` dan `employee_id` harus unik.
- Setiap surat tugas harus memiliki minimal satu peserta.
- Surat tugas menggunakan soft delete melalui `deleted_at`.
- Statistik tidak menghitung surat tugas yang telah dihapus secara soft delete.

### 6.3 Aturan penghitungan

- **Jumlah surat tugas:** jumlah surat tugas aktif yang unik.
- **Jumlah partisipasi:** jumlah relasi pegawai dengan surat tugas aktif.
- **Jumlah surat tugas per pegawai:** jumlah surat tugas aktif yang diikuti pegawai tersebut.
- **Total hari perjalanan pegawai:** jumlah hari inklusif dari tanggal berangkat sampai tanggal kembali pada setiap surat tugas yang diikuti.

Rumus hari perjalanan:

```text
jumlah_hari = tanggal_kembali - tanggal_berangkat + 1
```

Total hari pada statistik pegawai merupakan akumulasi hari perjalanan pegawai (*employee-days*), bukan jumlah hari kalender unik seluruh kegiatan OPD.

## 7. Aturan Bisnis

1. Nomor surat tugas tidak boleh duplikat dalam satu OPD.
2. Satu surat tugas wajib memiliki minimal satu peserta.
3. Pegawai tidak boleh tercatat dua kali pada surat tugas yang sama.
4. Pegawai nonaktif tidak dapat dipilih untuk surat tugas baru.
5. Riwayat pegawai nonaktif tetap dipertahankan.
6. Tanggal kembali tidak boleh lebih awal daripada tanggal berangkat.
7. Sistem memberikan peringatan jika pegawai memiliki perjalanan dengan tanggal yang bertumpang tindih.
8. Surat tugas yang dihapus secara soft delete tidak masuk statistik aktif.
9. Penghapusan dan perubahan data penting dicatat dalam activity log.

## 8. Import Excel

Aplikasi mendukung dua pendekatan:

1. Template Excel standar yang disediakan aplikasi.
2. File Excel lama milik OPD melalui pemetaan kolom (*column mapping*).

### 8.1 Alur impor

```text
Pilih file Excel
      |
      v
Baca sheet dan header
      |
      v
Deteksi / petakan kolom
      |
      v
Preview data
      |
      v
Validasi data
      |
      +---- Ada kesalahan? ---- Ya ----> Tampilkan kesalahan
      |                                  dan sediakan laporan error
      |
      Tidak
      |
      v
Konfirmasi operator
      |
      v
Proses dalam transaksi database
      |
      v
Ringkasan hasil impor
```

### 8.2 Ketentuan impor

- Impor data pegawai.
- Impor data surat tugas dan peserta.
- Beberapa baris dengan nomor surat tugas sama harus dikelompokkan menjadi satu surat tugas dengan banyak peserta.
- Pencocokan pegawai menggunakan NIP terlebih dahulu, kemudian nama.
- Nama yang ambigu harus dikonfirmasi operator.
- Validasi tanggal, kolom wajib, nomor surat tugas, dan peserta.
- Jika proses gagal, transaksi dibatalkan agar data tidak tersimpan sebagian.
- Sediakan ringkasan data berhasil dan gagal beserta file/baris error.

**Kebijakan duplikasi yang disarankan untuk versi awal:** nomor surat tugas yang sudah ada ditolak dan dilaporkan sebagai duplikat. Fitur pembaruan data melalui impor dapat ditambahkan kemudian dengan konfirmasi eksplisit.

## 9. Export Laporan

Format yang didukung:

- XLSX.
- PDF.
- CSV.

Laporan PDF dapat memuat:

- Logo OPD.
- Nama OPD.
- Judul laporan.
- Periode laporan.
- Tanggal cetak.
- Tabel data.
- Tempat dan tanggal penandatanganan.
- Nama dan NIP pejabat penandatangan dari pengaturan OPD.

## 10. Backup dan Restore

### Backup

- Operator dapat membuat backup database secara manual.
- Backup dapat disimpan ke folder lain atau media penyimpanan eksternal.
- Gunakan mekanisme backup SQLite yang aman ketika database sedang digunakan.
- Tampilkan lokasi dan waktu backup.

### Restore

- Operator memilih file backup.
- Aplikasi memvalidasi file sebelum restore.
- Tampilkan peringatan bahwa data saat ini akan digantikan.
- Buat backup kondisi database saat ini sebelum restore.
- Lakukan restore dengan mekanisme yang mencegah database menjadi korup.

## 11. Keamanan dan Keandalan

- Login lokal untuk satu operator.
- Password disimpan dalam bentuk hash, bukan plaintext.
- Database tidak dapat diakses langsung oleh frontend.
- Validasi input dilakukan pada backend Rust.
- Gunakan prepared statements untuk query SQL.
- Catat aktivitas penting melalui `activity_logs`.
- Gunakan soft delete untuk surat tugas.
- Lakukan backup berkala.
- Uji aplikasi ketika koneksi internet dinonaktifkan.

## 12. Deployment Windows 11

### 12.1 Target distribusi

Distribusi utama berupa installer Windows:

```text
SAIL-SPPD-BKAD-Setup.exe
```

Installer direkomendasikan menggunakan target NSIS dari Tauri Bundler.

### 12.2 Lokasi data pengguna

Database dan data operasional tidak disimpan di folder instalasi.

```text
%APPDATA%/
└── SAIL-SPPD-BKAD/
    ├── database/
    │   └── sail_sppd.sqlite
    ├── backups/
    ├── exports/
    ├── imports/
    ├── logs/
    └── config/
```

Lokasi aktual sebaiknya diperoleh dari Tauri `app_data_dir`, bukan dibentuk dengan mengasumsikan nama folder pengguna.

### 12.3 WebView2

Tauri pada Windows menggunakan Microsoft Edge WebView2 Runtime.

Windows 11 umumnya telah menyediakan WebView2 Runtime, tetapi aplikasi/installer tetap perlu memeriksa ketersediaannya dan memberikan instruksi yang jelas jika runtime tidak tersedia.

### 12.4 Build installer

Perintah build produksi:

```bash
npm run tauri build
```

Target NSIS perlu dikonfigurasi pada `tauri.conf.json`.

Contoh konfigurasi awal:

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "SAIL-SPPD BKAD",
  "version": "1.0.0",
  "identifier": "id.go.bkad.sail-sppd",
  "build": {
    "frontendDist": "../dist",
    "devUrl": "http://localhost:1420",
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build"
  },
  "bundle": {
    "active": true,
    "targets": ["nsis"],
    "shortDescription": "Sistem Administrasi Perjalanan Dinas BKAD",
    "windows": {
      "nsis": {
        "displayLanguageSelector": false
      }
    }
  }
}
```

Konfigurasi tersebut merupakan contoh baseline dan perlu disesuaikan dengan versi Tauri serta kebutuhan installer aktual.

### 12.5 Catatan pengembangan dari macOS

Pengembangan frontend dan sebagian backend dapat dilakukan pada macOS. Namun, pembuatan dan pengujian installer Windows paling andal dilakukan pada Windows 11.

Pilihan build Windows:

- Komputer Windows 11.
- Windows 11 virtual machine.
- CI/CD menggunakan Windows runner, misalnya GitHub Actions.

## 13. Rencana Implementasi

Estimasi awal: sekitar 18 hari kerja, bergantung pada kompleksitas file Excel OPD dan kebutuhan penyesuaian laporan.

| Tahap | Pekerjaan | Estimasi |
|---|---|---:|
| 1 | Setup Rust, Tauri 2, Vue 3 | 2 hari |
| 2 | SQLite dan migration | 2 hari |
| 3 | Modul bidang dan pegawai | 2 hari |
| 4 | Modul surat tugas dan peserta | 3 hari |
| 5 | Dashboard dan statistik | 2 hari |
| 6 | Import Excel | 2 hari |
| 7 | Export Excel, PDF, CSV | 2 hari |
| 8 | Backup dan restore | 1 hari |
| 9 | Pengujian dan build installer | 2 hari |
| **Total** | | **18 hari** |

## 14. Kriteria Penerimaan

Aplikasi dapat dinyatakan memenuhi baseline apabila:

- Dapat dipasang dan dijalankan pada Windows 11 64-bit.
- Dapat digunakan tanpa koneksi internet.
- Operator dapat login.
- Operator dapat mengelola bidang dan pegawai.
- Operator dapat membuat surat tugas dengan banyak peserta.
- Sistem dapat menghitung jumlah surat tugas per pegawai secara benar.
- Sistem dapat menampilkan riwayat perjalanan pegawai.
- Sistem dapat mengimpor template standar dan file Excel melalui pemetaan kolom.
- Sistem dapat mengekspor laporan XLSX, PDF, dan CSV.
- Backup dan restore dapat dilakukan dan diuji.
- Pembaruan aplikasi tidak menghapus database pengguna.
- Installer dapat digunakan pada komputer target tanpa memerlukan environment pengembangan.

## 15. Langkah Berikutnya

Urutan pekerjaan yang direkomendasikan:

1. Audit environment pengembangan Rust, Node.js, dan Tauri.
2. Inisialisasi project Tauri 2 + Vue 3 + TypeScript.
3. Membuat layout utama dan navigasi aplikasi.
4. Menyiapkan SQLite dan migration awal.
5. Mengimplementasikan modul master bidang dan pegawai.
6. Mengimplementasikan surat tugas dan peserta.
7. Mengembangkan dashboard, impor, laporan, dan backup.
8. Melakukan pengujian offline pada Windows 11.
9. Membuat installer `.exe`.

---

**Dokumen ini merupakan baseline arsitektur dan implementasi SAIL-SPPD BKAD.** Detail desain UI, spesifikasi field lengkap, kontrak IPC Commands, skema SQL final, dan test case teknis dapat dikembangkan menjadi dokumen tersendiri pada tahap berikutnya.
