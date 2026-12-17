# DESIGN.md · melaju.run (Versi 2.0)

> Acuan desain web app peserta `melaju.run` (Fokus UI/UX mobile · Beranda sinematik · GSAP · Aset logo PNG resmi & QR kustom). Dokumen ini berisi token warna, ukuran optis logo resmi, anatomi Hero Slider, jadwal gerak GSAP, serta aturan responsif hingga desktop.

## Design Read & Dial
- **Design Read:** Reading this as: editorial athletic Indonesian running discovery and race-pass web app featuring a full-bleed dawn photography hero slider on a dark `#09090C` canvas, crisp official PNG brand plaques, category shortcuts, and high-contrast solid-white QR tickets, dial ENERGY 2 / RHYTHM 2 / MOTION 2.
- **Dial:** `ENERGY 2 / RHYTHM 2 / MOTION 2`
  - **ENERGY 2:** Fotografi pelari penuh lebar pada hero (`min-height: clamp(380px, 60svh, 660px)`) yang menyatu ke dasar `#09090C` lewat gradasi multi-stop; CTA hero putih `#FAFAFC` berteks gelap `#09090C` untuk keterbacaan maksimal di atas foto.
  - **RHYTHM 2:** Beranda memadukan Hero Slider manual -> empat pintasan kategori -> rail `Di sekitar {Kota}` (`16:10`, teks di bawah foto) -> `Pendaftaran segera dibuka` -> `Sesuai jarakmu` / `Pilih jarak` -> `Kenali penyelenggara` -> `Kalender lari`.
  - **MOTION 2:** Transisi slide hero GSAP (`320ms` `power3.out` + fade metadata `100ms` keluar / `180ms` `8px` masuk), lockup Welcome `460ms` tanpa distorsi bentuk, Intro `260ms`, tekan tombol `90 + 140ms`, dan sheet modal `240ms`. Mode reduced motion (`prefers-reduced-motion: reduce` atau `data-motion="reduced"`) mengubah animasi menjadi perpindahan instan.

## Identitas Visual & Aset Resmi PNG (Bagian 03)
- **Lockup resmi (`public/images/melaju-lockup.png`):** Ukuran asli `821 x 181 px` (area terlihat penuh `821 x 181 px`, transparan, tinta hitam `#030201`).
  - Header Beranda & Ops (`sm`): lebar optis `114px` (dalam range `112-128px`).
  - Sidebar Desktop & Auth (`md`): lebar optis `124px`.
  - Welcome (`lg`): lebar optis `172px` (dalam range `160-184px`).
- **Ikon resmi (`public/images/melaju-icon.png`):** Ukuran asli `2034 x 1147 px` (area terlihat penuh `2034 x 1147 px`, transparan, tinta hitam `#000000`). Dipakai pada ikon aplikasi (`manifest.webmanifest`), favicon, kartu tiket (`28px`), dan logo pusat QR.
- **Alas terang lokal & proporsi:** Seluruh `BrandMark` merender `<img>` nyata dengan `object-fit: contain` (tanpa filter CSS global dan tanpa menggambar ulang logo). Karena PNG resmi bertinta hitam pekat, elemen di atas latar gelap atau foto memakai alas terang lokal (`#FAFAFC`, rasio kontras `19.89:1`) yang ikut menghormati sumber logo dinamis bila diberikan melalui prop `src`.

## QR Kustom pada Tiket (Bagian 03)
- Komponen [TicketQrCode.vue](file:///c:/laragon/www/MANGESTU%20DIGITAL/melaju.run/resources/js/components/TicketQrCode.vue) mencetak payload token acak asli (`qrcode`, dark `#09090C`, light `#FFFFFF`, margin `>= 4` modul) langsung bersama logo pusat ke dalam satu `<canvas>` beresolusi tinggi (tanpa menumpuk tag `<img>` kedua via CSS).
- Memakai koreksi kesalahan tingkat `H` saat logo pusat aktif (menggambar pelat putih internal ~22% lebar QR dengan logo terpusat ~16% lebar QR) dan tingkat `M` ketika tanpa logo, dengan reset berurutan (`renderSeq`) serta fallback berjenjang saat URL logo gagal dimuat.

## Palet Warna & Verifikasi Kontras
| Token | Nilai | Pemakaian | Kontras Terukur |
|---|---|---|---|
| `--canvas` | `#09090C` | Dasar halaman & penyatuan scrim hero | Dasar |
| `--surface` | `#17171C` | Kelompok input, kartu, tiket | Permukaan |
| `--raised` | `#24242C` | Sheet & pilihan aktif netral | Elevasi |
| `--ink` | `#FAFAFC` | Judul, teks utama, CTA primer hero | 19.08:1 di canvas |
| `--muted` | `#B7B7C2` | Lokasi, tanggal, metadata sekunder | 10.01:1 di canvas |
| `--accent` | `#FF5365` | CTA koral & indikator aktif | 6.32:1 di canvas |
| `--on-accent` | `#16090C` | Teks di atas tombol koral `#FF5365` | 6.19:1 di `#FF5365` |
| `--success` | `#70E6AC` | Terdaftar & sudah diambil | 12.88:1 di canvas |
| `--pending` | `#FFD17C` | Menunggu pembayaran / review | 13.89:1 di canvas |
| `--danger` | `#FF8793` | Kesalahan & aksi destruktif | 8.65:1 di canvas |
| `--focus` | `#9CD8FF` | Ring fokus keyboard `3px` | 12.95:1 di canvas |

## Skala Ruang, Beranda Sinematik & Responsif
- **Header Beranda:** Transparan pada `scrollY = 0` di atas hero (`y = 0-100px`) lalu opasitas naik bertahap hingga `0.94` (`rgba(9, 9, 12, 0.94)`) pada `scrollY >= 96px` tanpa menganimasikan blur.
- **Gestur Hero Slider:** Geser horizontal aktif hanya bila `slides.length > 1`, melewati zona tepi `24px` untuk menjaga gestur Back sistem, mengunci sumbu horizontal pada `|dx| > 8` & `|dx| > |dy| * 1.25` sambil membebaskan scroll vertikal (`touch-action: pan-y pinch-zoom`), berpindah pada `20%` lebar atau flick `> 0.45 px/ms`.
- **Breakpoint:** Dock kapsul mengambang khas iPhone (`4` tab, tinggi `64px`, `border-radius: 999px`, Liquid Glass dengan fallback solid `#18181F`) pada `< 960px`; grid kartu 2 kolom pada `600-959px`; sidebar mengambang membulat (`track 280px`, `inset 16px`, `border-radius: 28px`, pill indikator vertikal GSAP + kartu profil bawah) + hero membulat (`28px`, fokus pelari kanan `object-position: 68% 30%`) + detail sticky pada `>= 960px`.

## Dynamic Brand Intro & Welcome Experience (Versi 2.1)
- **Identitas & Permukaan Splash:** Kanvas `#FFFFFF` penuh (`100dvh`, aman iOS/Android notch), siluet hitam resmi `#000000` (`public/images/melaju-icon.png`, `2034x1147`), lockup horizontal (`public/images/melaju-lockup.png`, `821x181`), tanpa gradien dekoratif, tanpa spinner atau progress bar.
- **Masking & Clip Geometry Terukur:** `ArtworkMask` menerapkan `-webkit-mask-image` + `mask-image` (dengan fallback ikon hitam via `@supports`) agar seluruh 24+ ilustrasi (`public/images/artwork/splash/*.webp`, `480x270`, worst-case 8-cut `468.9 KB`) bergerak halus (`1.04-1.12` pan) hanya pada layer foto internal. `WordmarkReveal` mengisolasi wordmark pada `clip-path: inset(0 0 0 30.33%)` saat ikon bergeser tepat ke offset `dx = -0.35079 * W`, `dy = -0.11878 * H`.
- **Koreografi 6 Scene & Aturan Tampil:**
  - Kunjungan pertama (`full`, `~2.95s`): Kedatangan ikon (`0.00-0.28s`) -> 8 potongan editorial (`[220, 190, 165, 150, 135, 130, 150, 230] ms`) -> impact `1 -> 1.08 -> 1` -> kembali hitam -> reveal wordmark -> handoff shared-element ke header lockup.
  - Sesi baru pengguna kembali (`short`, `~1.4s`): 4 potongan cepat.
  - Navigasi internal, Back browser, rute kritis (`/event/*/daftar`, `/pesanan/*`, `/tiket*`, `/tickets/*`, `/me/*`, `/masuk`), dan `prefers-reduced-motion`: tidak menunda aksi pengguna. Sentuh di mana saja setelah `400ms` melewati intro secara halus.
- **Copy Welcome (Bagian 11):** Judul *"Setiap langkah punya cerita."*, isi *"Temukan event, bertemu komunitas, dan nikmati setiap perjalanan dengan caramu sendiri."*, CTA primer *"Mulai Melaju"* (`/intro`), CTA sekunder *"Jelajahi Event"* (`/home`), dan tautan *"Masuk"* di pojok kanan atas.
- **Dev Preview Mode (`/dev/brand-motion`):** Tersedia saat `DEMO_LOGIN_ENABLED=true` (`404` di produksi) dengan kontrol timeline lengkap dan galeri visual seluruh artwork di dalam masker resmi.

## Autentikasi Peserta · Masuk, Buat Akun & Pulihkan (Bagian 05.3 Mobile UX v2)
- **Komposisi & Skala Kolom:** Kanvas penuh `#09090C` tanpa kartu pembungkus form, satu kolom terpusat `max-width: 420px` (tanpa bingkai ponsel di desktop), gutter `20px` (`>= 360px`) / `16px` (`< 360px`), header `56px` berisi tombol kembali `48x48px` dan `BrandMark` `size="auth"` (`108px` dengan alas `#FAFAFC` `19.89:1`).
- **Fragmen Artwork Dekoratif:** Satu karya konsisten per sesi (`/images/artwork/solo-01.webp`, `135px` rata kanan) memudar lembut ke `#09090C` di belakang area napas (`84px` pada `/masuk`, `32px` pada `/daftar` dan `/pulihkan`), otomatis runtuh jika gambar gagal dimuat atau viewport pendek (`max-height: 600px`, misal keyboard terbuka).
- **Input & CTA Terukur (WCAG AA):** Input `min-height: 56px`, radius `16px`, latar `#17171C`, border `#646472` (`3.42:1` di `#09090C`), teks `#FAFAFC` (`17.13:1`), placeholder `#9A9AA8` (`6.43:1` di `#17171C`), fokus `#9CD8FF` (`140ms`, tanpa pergeseran ukuran). CTA primer putih `#FAFAFC` bertinta `#09090C` (`19.08:1`), tinggi `54px`, radius `18px`.
- **Konteks & Transisi:** `/masuk` dan `/daftar` membaca konteks `?next=` (`event` -> nama acara, `tickets` -> akses tiket) serta memelihara email draf hanya di memori (`useAuthFlow.ts`, tidak pernah menyimpan kata sandi di storage/URL). Tombol kembali menghindari putaran `/masuk <-> /daftar`. Opsi Google hanya tampil bila backend menyediakan URL aktif.
