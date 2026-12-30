# Asset SAIL-SPPD (Sistem Arsip & Informasi Laporan SPPD) — BKAD Kota Tanjungpinang

## Isi paket
- icon/app.ico — ikon aplikasi Windows (multi-ukuran 16–256), untuk shortcut/exe/installer
- icon/app-icon.png — ikon 512x512
- icon/icon-{16,24,32,48,64,128,256,512,1024}.png — ikon per ukuran
- maskot/maskot-mengarsipkan.png — pose mengarsipkan, latar transparan
- maskot/maskot-memeriksa.png — pose memeriksa, latar transparan
- maskot/maskot-merayakan.png — pose merayakan, latar transparan
- maskot/*-512.png — versi lebar 512px untuk UI
- brand/brand-sheet.png — panduan brand lengkap
- brand/palette.json / palette.css — palet warna (primer merah crimson)

## Cara pakai
Salin folder ini ke proyek, misalnya `assets/`, lalu rujuk file-nya dari kode.

Electron (package.json > build):
  "win": { "icon": "assets/icon/app.ico" }
  BrowserWindow: icon: path.join(__dirname, 'assets/icon/app-icon.png')

Tauri (tauri.conf.json):
  "bundle": { "icon": ["assets/icon/icon-32.png","assets/icon/icon-128.png","assets/icon/icon-256.png","assets/icon/app.ico"] }

.NET / WinForms / WPF: atur Application Icon ke assets/icon/app.ico;
gambar maskot dimuat dari assets/maskot/*.png (transparan, tinggal ditempel di form).

Python (PyInstaller):
  pyinstaller --icon=assets/icon/app.ico --add-data "assets;assets" main.py
  Tkinter: root.iconbitmap('assets/icon/app.ico')

Web/desktop HTML: <link rel="icon" href="assets/icon/icon-32.png">
