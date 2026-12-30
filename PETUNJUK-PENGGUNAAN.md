# Alur & Petunjuk Cara Penggunaan Aplikasi SAIL-SPPD BKAD

Panduan langkah demi langkah bagi admin/operator dalam mengoperasikan aplikasi desktop **SAIL-SPPD BKAD** (*Sistem Arsip & Informasi Laporan SPPD*) di Windows 11. Aplikasi ini berjalan sepenuhnya **offline** menggunakan database lokal.

---

## Ringkasan Alur Penggunaan Aplikasi

```mermaid
flowchart TD
    A["1. Instalasi & Buka Aplikasi SAIL-SPPD BKAD"] --> B["2. Login Awal (admin / admin123) & Ganti Password"]
    B --> C["3. Pengaturan & Backup: Identitas OPD, Logo, Penandatangan & Realisasi LRA"]
    C --> D["4. Master Data: Isi Bidang -> Isi Pegawai & Nama Tanpa Gelar"]
    D --> E{"5. Cara Input Perjalanan Dinas"}
    E -- "Input Manual" --> F1["Menu Surat Tugas: Catat ST & Centang Peserta"]
    E -- "Impor Massal" --> F2["Menu Impor Excel: Mapping Kolom & Validasi"]
    F2 --> F3["Lengkapi Biaya/TBK/Hotel/Tiket via Ubah Surat Tugas"]
    F1 --> G["Scroll ke Bawah -> Panel Rincian SPPD, Kwitansi & Biaya per Peserta"]
    F3 --> G
    G --> H{"Jenis Perjalanan"}
    H -- "Luar Daerah (8a)" --> I1["Isi SPPD, TBK, Uang Harian, Transport, Taksi, Hotel & Tiket"]
    H -- "Dalam Daerah (8b)" --> I2["Isi SPPD, TBK, Uang Harian/Hari, Transport & Biaya Lain"]
    I1 --> J["6. Simpan Surat Tugas & Pantau di Dashboard"]
    I2 --> J
    J --> K["7. Laporan & Ekspor: Pilih Template Lampiran 8a & 8b atau Laporan Lain"]
    K -- "Excel (.xlsx)" --> L1["Hasil: 1 File (Sheet LAMPIRAN 8a & Sheet Lampiran 8b)"]
    K -- "PDF (.pdf)" --> L2["Hasil: 2 File PDF Terpisah (8a A3 & 8b A4)"]
    L1 --> M["8. Backup Database Berkala (.sqlite)"]
    L2 --> M
```

---

## 1. Instalasi & Menjalankan Aplikasi

1. Jalankan installer `SAIL-SPPD BKAD_1.0.0_x64-setup.exe`.
2. Ikuti proses instalasi hingga selesai, lalu buka **SAIL-SPPD BKAD** dari Start Menu atau shortcut Desktop.
3. Seluruh data operasional otomatis disimpan secara lokal di:
   `%APPDATA%\SAIL-SPPD-BKAD\`
   *(Pembaruan versi aplikasi di kemudian hari tidak akan menghapus database ini).*

---

## 2. Login Pertama Kali & Ganti Password

1. Pada halaman **Masuk Operator**, masukkan kredensial bawaan:
   - **Username**: `admin`
   - **Password**: `admin123`
2. Klik **Masuk ke Aplikasi**.
3. Setelah masuk, segera ubah password melalui menu **Pengaturan & Backup** → tab **Akun Operator**:
   - Isi **Password Saat Ini**, **Password Baru** (minimal 4 karakter), dan **Konfirmasi Password Baru**.
   - Klik **Perbarui Password**.

---

## 3. Mengatur Identitas OPD, Logo, Penandatangan & Realisasi LRA

Pengaturan ini dipakai sebagai kop instansi, tanda tangan PDF/Excel, serta angka pembanding Realisasi LRA pada template **Lampiran 8a & 8b**.

1. Buka menu **Pengaturan & Backup** di sidebar kiri → tab **Identitas OPD & Penandatangan**.
2. Lengkapi data instansi & pejabat:
   - **Nama OPD** *(wajib)*, **Singkatan OPD**, dan **Kota/Tempat TTD**.
   - **Alamat**, **Telepon**, dan **Email**.
   - **Jabatan Penandatangan**, **Nama Pejabat**, dan **NIP Pejabat**.
3. Lengkapi bagian **Realisasi LRA (Pembanding Lampiran 8a & 8b)** jika ingin menghitung selisih otomatis terhadap LRA:
   - **Realisasi Perjadin Luar Daerah sesuai LRA (Rp)** *(pembanding di Lampiran 8a)*.
   - **Realisasi Perjadin Dalam Daerah sesuai LRA (Rp)** *(pembanding di Lampiran 8b)*.
4. Klik **Simpan Pengaturan OPD**.
5. Pada panel **Logo OPD** di sebelah kanan, klik **Unggah Logo** untuk memilih gambar berformat `.png` atau `.jpg`/`.jpeg`.

---

## 4. Mengelola Master Bidang

Isi data bidang terlebih dahulu agar dapat dikaitkan ke pegawai.

1. Buka menu **Bidang**, lalu klik **Tambah Bidang**.
2. Isi **Nama Bidang** *(wajib)*, **Deskripsi** *(opsional)*, dan pastikan **Bidang berstatus Aktif** tercentang.
3. Klik **Simpan**.
4. Gunakan ikon **Pensil** untuk mengubah data atau ikon **Power** untuk mengaktifkan/menonaktifkan bidang.

---

## 5. Mengelola Master Pegawai

1. Buka menu **Pegawai**, lalu klik **Tambah Pegawai**.
2. Isi data pegawai:
   - **Nama Lengkap (Dengan Gelar)** *(wajib)*.
   - **Nama Lengkap Tanpa Gelar (Untuk Lampiran 8a/8b)** — bisa diisi manual atau klik tombol **Isi Otomatis Tanpa Gelar** di kanan atas kolom agar gelar depan/belakang otomatis dibersihkan.
   - **NIP** *(opsional, tetapi jika diisi harus unik)*, **Bidang**, **Jabatan**, **Pangkat**, dan **Golongan**.
   - Centang **Pegawai berstatus Aktif**.
3. Klik **Simpan**.

### Memantau Riwayat & Jumlah Perjalanan per Pegawai
- Pada tabel **Pegawai**, terlihat langsung kolom **Dalam Daerah**, **Luar Daerah**, dan **Total ST** per pegawai.
- Klik ikon **Riwayat (Jam)** pada kolom Aksi untuk melihat daftar surat tugas dan rincian Dalam/Luar Daerah milik pegawai tersebut.
- Klik ikon **Power** untuk menonaktifkan pegawai yang sudah pindah/pensiun (data riwayat lamanya tetap tersimpan di laporan).

---

## 6. Mencatat Surat Tugas & Rincian Lampiran 8a / 8b

Menu **Surat Tugas** merupakan inti penginputan data operasional sekaligus sumber pengisian kolom **Lampiran 8a (Luar Daerah)** dan **Lampiran 8b (Dalam Daerah)**.

```mermaid
flowchart LR
    S1["Klik Catat ST / Ikon Pensil"] --> S2["Isi Data ST, Tujuan & Instansi Tujuan"]
    S2 --> S3["Centang Pegawai Peserta"]
    S3 --> S4["Scroll ke Bawah -> Pilih Tab Peserta"]
    S4 --> S5["Isi SPPD, TBK, Rincian Biaya, Hotel & Tiket"]
    S5 --> S6["Simpan Surat Tugas"]
```

### 6.1 Mencatat Surat Tugas Baru (atau Melengkapi Data Lama)
1. Buka menu **Surat Tugas**:
   - Untuk data baru: klik **Catat Surat Tugas**.
   - Untuk melengkapi data yang sudah pernah dibuat (misalnya rincian biayanya masih kosong/`null`): klik ikon **Pensil (`Ubah Surat Tugas & Rincian Biaya`)** di kolom **Aksi**.
2. Isi **informasi surat tugas** di panel kiri atas:
   - **Nomor Surat Tugas** *(wajib & unik)* dan **Tanggal Surat Tugas**.
   - **Jenis Perjalanan**: pilih **Dalam Daerah (Lampiran 8b)** atau **Luar Daerah (Lampiran 8a)**.
   - **Daerah / Tempat Tujuan** *(wajib)* dan **Instansi Tujuan** *(ditampilkan di kolom Instansi Tujuan pada Lampiran 8a)*.
   - **Dalam Rangka / Keperluan** *(wajib)*.
   - **Tanggal Berangkat** dan **Tanggal Kembali** *(lama hari dihitung otomatis secara inklusif)*.
   - **Catatan** *(opsional)*.
3. Pilih peserta di panel kanan atas (**Pegawai Peserta**):
   - Cari nama/NIP pegawai aktif, lalu centang **minimal 1 pegawai**.
   - Jika ada peserta yang jadwalnya berbenturan dengan surat tugas lain, kotak **Peringatan Jadwal Tumpang Tindih** akan muncul otomatis sebagai pengingat.
4. **Scroll ke bawah** di dalam popup untuk mengisi panel **Rincian SPPD, Kwitansi & Biaya per Peserta** *(panel ini otomatis muncul setelah minimal 1 peserta dicentang)*:
   - Jika peserta lebih dari 1 orang, klik **tab nama masing-masing peserta**. Anda juga dapat memakai tombol **Salin Rincian Ini ke Peserta Lain** bila rinciannya seragam.
   - Isi kelompok input berikut sesuai jenis perjalanan:
     1. **SPPD & Kwitansi**: `No. SPPD`, `Tanggal SPPD`, `No. TBK / Kwitansi`, dan `Tanggal Bukti`.
     2. **Rincian Biaya**:
        - Jika **Luar Daerah (Lampiran 8a)**: `Uang Harian (Rp)`, `Transport Pswt/Kapal/Bus` *(bisa klik `= Pergi+Pulang` untuk menjumlahkan harga tiket berangkat + kembali otomatis)*, `Taksi Bandara/Pelabuhan`, `Biaya Penginapan (Rp)`, `Uang Representasi (Rp)`, dan `Sewa Kendaraan (Rp)`. Totalnya otomatis dihitung sebagai **Jumlah Dibayarkan**.
        - Jika **Dalam Daerah (Lampiran 8b)**: `Uang Harian / Hari (Rp)` *(otomatis dikalikan jumlah hari menjadi Total Uang Harian)*, `Bantuan Transport (Rp)`, dan `Biaya Lain / Kontribusi (Rp)`.
     3. **Data Akomodasi / Penginapan** *(khusus Luar Daerah)*: `Nama Penginapan / Hotel`, `No. Bill / Folio`, `No. Kamar`, `Check In`, dan `Check Out`.
     4. **Transportasi Berangkat** & **Transportasi Kembali** *(khusus Luar Daerah)*: `Maskapai/Kapal/Bus`, `No. Tiket`, `No. Flight`, `Jam`, `No. Kursi`, `Tanggal`, `Asal`, `Tujuan`, serta `Harga Tiket Berangkat (Rp)` / `Harga Tiket Kembali (Rp)`.
5. Klik **Simpan Surat Tugas**.

### 6.2 Filter, Detail, Hapus & Pulihkan Surat Tugas
- Gunakan bar filter untuk menyaring berdasarkan kata kunci, **Pegawai**, **Jenis Perjalanan**, **Bidang**, atau **Tahun**. Di bawah filter muncul ringkasan **Dalam Daerah**, **Luar Daerah**, dan **Total** sesuai filter aktif.
- Ikon **Mata**: melihat detail surat tugas beserta peserta.
- Ikon **Tempat Sampah**: menghapus surat tugas (*soft delete*). Untuk mengembalikan data yang terhapus, centang **Tampilkan yang dihapus** lalu klik ikon **Pulihkan**.

---

## 7. Memantau Dashboard

1. Buka menu **Dashboard**.
2. Gunakan dropdown **Filter Pegawai** (untuk melihat statistik seluruh pegawai atau per 1 pegawai) dan dropdown **Tahun**.
3. Informasi yang ditampilkan meliputi:
   - **4 Kartu Ringkasan**: Pegawai Aktif, Total Surat Tugas / Total Perjalanan Pegawai, Dalam Daerah, dan Luar Daerah.
   - **Grafik Perjalanan Dinas per Bulan** (perbandingan Dalam Daerah vs Luar Daerah).
   - **Grafik Perbandingan Jenis Perjalanan**.
   - **Rekap Total Perjalanan Dinas per Pegawai** (jumlah Dalam Daerah, Luar Daerah, dan Total Perjalanan tiap pegawai).
   - **10 Pegawai Surat Tugas Terbanyak**, **Statistik Berdasarkan Bidang**, dan **Surat Tugas Terbaru**.

---

## 8. Mengimpor Data dari Excel

Menu **Impor Excel** memudahkan input massal menggunakan template standar maupun file Excel OPD.

1. Buka menu **Impor Excel**.
2. Pilih **Jenis Data Impor**: **Surat Tugas & Peserta** atau **Master Pegawai**.
   - *(Klik **Unduh Template** di kanan atas bila ingin menggunakan format template bawaan).*
   - *(Untuk surat tugas dengan banyak peserta, buat 1 baris per peserta dengan **Nomor Surat Tugas** yang sama).*
3. Klik **Pilih File** (`.xlsx` / `.xls`), lalu pilih **Sheet**.
4. Cocokkan kolom pada bagian **Pemetaan Kolom Excel** untuk semua kolom wajib bertanda `*`.
5. Klik **Validasi & Preview Impor**:
   - Selesaikan data yang ditandai ambigu (nama sama tanpa NIP) pada **Konfirmasi Pegawai Ambigu**.
   - Perbaiki data jika masih ada baris error.
6. Setelah **Error: 0** dan **Ambigu: 0**, klik **Konfirmasi & Proses Impor**.
7. *(Catatan: setelah impor surat tugas massal, Anda dapat melengkapi rincian biaya/TBK/hotel/tiket per peserta melalui menu **Surat Tugas** → ikon **Pensil**).*

---

## 9. Membuat & Mengekspor Laporan

Buka menu **Laporan & Ekspor**, lalu pilih **Jenis Laporan** serta filter (**Tahun**, **Jenis Perjalanan**, **Bidang**, **Pegawai**, dan **Rentang Tanggal**).

### 9.1 Ekspor Template BPK (Lampiran 8a & 8b)
1. Pilih jenis laporan: **`Template Rekap Belanja Perjadin (Lampiran 8a & 8b — 2 Sheet/2 PDF)`**.
2. Periksa pratinjau pada dua tab:
   - **Lampiran 8a — Luar Daerah** (lengkap dengan Total Rekap, Realisasi LRA, dan Selisih).
   - **Lampiran 8b — Dalam Daerah** (lengkap dengan Total Rekap, Realisasi LRA, dan Selisih).
3. Klik tombol ekspor di kanan atas:
   - **Ekspor XLSX (2 Sheet)**: menghasilkan **1 file Excel** berisi 2 sheet sekaligus (**`LAMPIRAN 8a`** 46 kolom beserta rumus Excel `=SUM(...)` dan **`Lampiran 8b`** 19 kolom).
   - **Ekspor PDF (2 File)**: menghasilkan **2 file PDF terpisah** di folder pilihan Anda (`*_Lampiran_8a_Luar_Daerah.pdf` ukuran A3 Landscape dan `*_Lampiran_8b_Dalam_Daerah.pdf` ukuran A4 Landscape).

### 9.2 Ekspor Laporan Lainnya (XLSX / PDF / CSV)
Jenis laporan lain yang tersedia:
- **Riwayat Perjalanan per Pegawai** *(kolom: No, No. Surat Tugas, Nama, NIP, Bidang, Tujuan, Keperluan, Dalam Daerah, Luar Daerah, Total Perjalanan, Total)*.
- **Rekap Perjalanan per Pegawai (Dalam & Luar Daerah)**.
- **Seluruh Surat Tugas**, **Perjalanan Dalam Daerah**, **Perjalanan Luar Daerah**.
- **Rekap per Bidang**, **Rekap Bulanan**, **Rekap Tahunan**, dan **Total Hari Perjalanan per Pegawai**.

---

## 10. Backup & Restore Database

1. Buka **Pengaturan & Backup** → tab **Backup & Restore Database**.
2. **Membuat Backup**:
   - Klik **Backup Cepat ke Folder Aplikasi** untuk menyimpan ke `%APPDATA%\SAIL-SPPD-BKAD\backups\`.
   - Klik **Simpan ke Folder Eksternal...** untuk menyimpan salinan `.sqlite` ke flashdisk atau folder pilihan lain.
3. **Melakukan Restore**:
   - Pilih file backup melalui **Pilih File...** (atau pilih dari daftar riwayat backup lokal).
   - Periksa ringkasan validasi, lalu klik **Restore Sekarang (Timpa Data Aktif)**.
   - Aplikasi otomatis membuat backup pengaman (`pre_restore_*.sqlite`) sebelum menimpa database aktif.

---

## 11. Pemecahan Masalah Singkat

| Masalah | Solusi |
|---|---|
| Kolom `Instansi Tujuan`, `No. TBK`, biaya, hotel, atau tiket di Lampiran 8a tampil `null` / `Rp 0` | Buka menu **Surat Tugas** → klik ikon **Pensil** pada surat tugas terkait → isi **Instansi Tujuan**, lalu **scroll ke bawah** ke panel **Rincian SPPD, Kwitansi & Biaya per Peserta** dan simpan. |
| Panel `Rincian SPPD, Kwitansi & Biaya per Peserta` tidak terlihat di form Surat Tugas | Pastikan minimal **1 pegawai peserta sudah dicentang**, lalu **scroll ke bawah** di dalam popup form tersebut. |
| Error impor Excel: *"Pegawai tidak ditemukan"* | Impor atau input dulu pegawai bersangkutan di menu **Pegawai** sebelum mengimpor Surat Tugas. |
| Pegawai tidak muncul di pilihan peserta Surat Tugas | Cek menu **Pegawai** dan pastikan statusnya **Aktif**. |
| Nomor surat tugas ditolak karena duplikat | Nomor surat tugas harus unik. Cek apakah nomor tersebut sudah dipakai (termasuk data terhapus bila *Tampilkan yang dihapus* aktif). |
| Logo tidak muncul di hasil ekspor PDF | Unggah ulang file `.png`/`.jpg` melalui **Pengaturan & Backup** → **Logo OPD**. |
