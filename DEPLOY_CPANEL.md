# Panduan Deploy melaju.run ke cPanel (Laravel for Rust)

Paket deploy dibuat langsung dari laptop setelah build frontend (`npm run build`), sehingga di server cPanel tidak perlu menjalankan Node atau Vite lagi.

## 1. Buat ZIP di Laptop

Jalankan satu perintah berikut di root proyek:

```powershell
npm run pack:cpanel
```

Perintah tersebut akan:
1. Menjalankan `npm run types:check` dan `npm run build` (menghasilkan folder `public/build/`).
2. Mengemas file aplikasi yang bersih ke `dist/melaju-cpanel-deploy.zip` dengan pemisah path POSIX (`/`) agar aman diekstrak di Linux/cPanel.

Isi yang masuk ke dalam ZIP:
- `Cargo.toml`, `Cargo.lock`, `build.rs`, `.env.example`, `DEPLOY_CPANEL.md`
- `src/` (kode backend Rust)
- `database/` (migrations, schema, seeders)
- `resources/views/` (`app.html`)
- `public/` (aset statis, logo, cover foto, serta hasil `public/build/`)
- `scripts/` (`remove_bg.py` jika dipakai)
- Folder kosong `storage/app/public/` dan `storage/logs/`

File lokal seperti `target/`, `node_modules/`, `.git/`, `.cargo/`, `.venv-rembg/`, dan `.env` lokal tidak ikut terbawa ke ZIP.

## 2. Upload dan Ekstrak di cPanel

1. Buka **File Manager** di cPanel (atau upload via SFTP), lalu buat folder khusus aplikasi, misalnya `~/melaju-app` di luar `public_html`.
2. Upload `dist/melaju-cpanel-deploy.zip` ke folder tersebut, lalu klik **Extract**.
3. Pastikan folder `storage/` memiliki izin tulis (writable).

## 3. Siapkan `.env` Produksi di cPanel

Salin `.env.example` menjadi `.env` di folder aplikasi, lalu sesuaikan minimal baris berikut:

```env
APP_NAME=melaju.run
APP_ENV=production
APP_DEBUG=false
APP_URL=https://domain-kamu.com
APP_KEY=base64:ISI_DENGAN_KEY_PRODUKSI

OSM_TILE_URL=https://tile.openstreetmap.org/{z}/{x}/{y}.png
OSM_TILE_ATTRIBUTION="© OpenStreetMap contributors"

DB_CONNECTION=postgres
DATABASE_URL=postgres://USER_DB:PASSWORD_DB@127.0.0.1:5432/NAMA_DB

SESSION_DRIVER=database
CACHE_STORE=database
QUEUE_CONNECTION=sync
```

Catatan `QUEUE_CONNECTION`: gunakan `sync` bila cPanel hanya mengizinkan satu proses aplikasi, atau biarkan `database` jika kamu menjalankan worker terpisah (`./target/release/melaju-run queue:work`).

## 4. Compile dan Jalankan di Terminal cPanel

Masuk ke folder aplikasi lewat **Terminal** cPanel atau SSH, lalu jalankan:

```bash
cargo build --release
./target/release/melaju-run key:generate --show
```

Salin hasil `key:generate` ke `APP_KEY=` di `.env` bila belum terisi. Setelah `.env` siap, jalankan migrasi, seeder awal (opsional untuk event `TESTRUN2027` dan `Surakarta Melaju`), lalu jalankan aplikasi sesuai manager Laravel for Rust di cPanel kamu:

```bash
./target/release/melaju-run migrate --force
./target/release/melaju-run db:seed
./target/release/melaju-run serve
```
