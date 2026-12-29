# smart-sort

CLI & Real-Time File Organization Daemon berbasis Rust untuk merapikan folder `Downloads` secara otomatis di Windows.

## Fitur Utama

- **Real-Time Watcher (`notify`)**: Memantau file baru/berubah secara non-recursive dan merapikannya otomatis setelah jeda singkat (~1 detik).
- **Mode Sekali Jalan (`--once`)**: Merapikan seluruh file yang sudah ada di folder target lalu keluar.
- **Dry-Run (`--dry-run`)**: Simulasi perpindahan file tanpa memindahkan file apa pun.
- **Smart Rules (`config.toml`)**: Prioritas berdasarkan kata kunci (`keyword_rules`, case-insensitive) lalu ekstensi (`extension_rules`). Otomatis membuat `config.toml` default jika belum ada.
- **Anti-Collision (Safe Move)**: Tidak pernah menimpa file yang sudah ada; otomatis rename menjadi `nama(1).ext`, `nama(2).ext`, dst.
- **Timestamped Logging**: Menampilkan log rapi ber-timestamp menggunakan `chrono`.

## Build

Pastikan Rust toolchain sudah terpasang, lalu jalankan:

```powershell
cargo build --release
```

Hasil binary berada di `target\release\smart-sort.exe`.

## Cara Pakai

### 1. Mode Daemon (Default)
Memantau folder `Downloads` user secara terus-menerus:

```powershell
.\target\release\smart-sort.exe
```

Memantau folder tertentu:

```powershell
.\target\release\smart-sort.exe --path "D:\TargetFolder"
```

### 2. Mode Sekali Jalan (`--once`)
Merapikan semua file yang sudah ada lalu keluar:

```powershell
.\target\release\smart-sort.exe --once
```

### 3. Mode Simulasi (`--dry-run`)
Melihat rencana perpindahan tanpa mengubah file:

```powershell
.\target\release\smart-sort.exe --once --dry-run
```

### 4. Custom Config (`--config`)
Menentukan lokasi file konfigurasi TOML:

```powershell
.\target\release\smart-sort.exe --config "D:\SmartSort\my-config.toml"
```

## Contoh Edit `config.toml`

Secara default `smart-sort` akan membuat `config.toml` di folder yang sama dengan executable:

```toml
ignore_extensions = ["crdownload", "part", "tmp", "opdownload"]

[[keyword_rules]]
keywords = ["invoice", "kwitansi"]
folder = "Keuangan"

[[keyword_rules]]
keywords = ["skripsi", "makalah"]
folder = "Kampus"

[extension_rules]
Arsip = ["zip", "rar", "7z", "tar", "gz"]
Audio = ["mp3", "wav", "flac", "m4a", "ogg"]
Dokumen = ["pdf", "docx", "doc", "txt", "xlsx", "pptx", "csv", "md"]
Gambar = ["jpg", "jpeg", "png", "gif", "webp", "svg", "ico"]
Installer = ["exe", "msi", "apk", "iso"]
Kode = ["rs", "py", "js", "ts", "html", "css", "json", "sql"]
Video = ["mp4", "mkv", "avi", "mov", "webm"]
```
