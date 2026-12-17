# Panduan Deploy melaju.run ke Railway (Gratis / Free Tier)

Aplikasi ini sudah memakai `Dockerfile` + `railway.toml` sehingga Railway otomatis membangun frontend Vite dan backend Rust, menjalankan migrasi PostgreSQL, serta mengisi data awal (`TESTRUN2027` dan `Surakarta Melaju`).

## 1. Push Proyek ke GitHub

Di root folder proyek, inisialisasi git (jika belum) lalu push ke repository GitHub baru (boleh Private):

```powershell
git init
git branch -M main
git add .
git commit -m "Ready for Railway Docker deploy"
git remote add origin https://github.com/USERNAME_KAMU/melaju-run.git
git push -u origin main
```

Pastikan `.env` dan `dist/` tidak ikut ter-commit (sudah diabaikan lewat `.gitignore`).

## 2. Buat Project di Railway

Pada layar popup **New Project** di Railway:
1. Klik **GitHub Repository** lalu pilih repo `melaju-run` milikmu (atau klik **Empty Project**, lalu tambahkan **PostgreSQL** dan **GitHub Repository**).
2. Jika PostgreSQL belum ada di canvas project yang sama, klik **+ Create** -> **Database** -> **Add PostgreSQL**.

## 3. Atur Variables di Service `melaju-run`

Buka tab **Variables** pada service `melaju-run` (bukan service Postgres), lalu tambahkan atau hubungkan variabel berikut:

```env
DATABASE_URL=${{Postgres.DATABASE_URL}}
APP_KEY=base64:ISI_DARI_KEY_GENERATE_SHOW
APP_URL=https://melaju.mangestuelektronika.my.id
```

Catatan:
- Klik **Reference Variable** jika nama service database di canvas bukan `Postgres` agar nilainya cocok otomatis.
- Generate `APP_KEY` di laptop lewat `cargo run -- key:generate --show` (atau biarkan log boot pertama mencetak key, lalu tempel ke `APP_KEY` agar sesi login user tidak ter-reset saat restart).
- Variabel lain (`APP_ENV=production`, `DB_CONNECTION=postgres`, `QUEUE_CONNECTION=sync`, `PORT`, `RUN_MIGRATIONS=true`, `RUN_SEED=true`) sudah otomatis ditangani oleh `Dockerfile` dan `docker-entrypoint.sh`.

## 4. Sambungkan Subdomain cPanel ke Railway

1. Di Railway, buka service `melaju-run` -> **Settings** -> **Networking** -> **Public Networking** -> **Custom Domain**.
2. Masukkan `melaju.mangestuelektronika.my.id`, lalu salin target **CNAME** yang diberikan Railway.
3. Buka **cPanel -> Zone Editor -> Manage `mangestuelektronika.my.id`**.
4. Hapus atau ubah record `A` lama untuk `melaju.mangestuelektronika.my.id`, ganti menjadi record **CNAME**:
   - **Name:** `melaju` (atau `melaju.mangestuelektronika.my.id.`)
   - **Record / Target:** target domain `*.up.railway.app` dari Railway.
5. Tunggu propagasi DNS (biasanya beberapa menit), lalu buka `https://melaju.mangestuelektronika.my.id`.

## 5. Volume Permanen (Opsional)

Jika ingin file upload poster runner di `/app/storage` tidak hilang saat redeploy, tambahkan **Volume** di Railway yang di-mount ke `/app/storage`.
