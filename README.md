# melaju.run · Brief platform multi-event dan aplikasi peserta
**Brief implementasi untuk Gemini dan tim pengembang · 8 Desember 2026 · Mangestu Digital**

Saat peserta membuka melaju.run, layar pertama langsung bisa dipakai untuk menemukan event atau membuka tiket yang sudah dimiliki. Di HP, aplikasi mengisi seluruh ruang WebView. Di desktop, aplikasi yang persis sama berjalan di panel potret **9:16 di pojok kanan atas**. Bidang kiri cukup berupa latar polos. Seluruh backend memakai **Laravel Rust resmi**, termasuk registrasi, akses peserta, tiket, antrean media, dan pekerjaan ekspor. Frontend memakai Vue 3, TypeScript, dan Inertia.

## Alur operasional dari pembuatan event sampai galeri

Platform melayani banyak penyelenggara. Satu klien dapat mengelola beberapa event. Setiap event memiliki jadwal, kategori, kuota, metode pembayaran, petugas, perangkat TV, lokasi check-in, dan koleksi foto sendiri. Dari aplikasi peserta yang sama, seseorang dapat mendaftar beberapa acara dan membuka tiket masing-masing.

| Tahap | Siapa dan apa yang terjadi | Yang dilihat peserta |
|---|---|---|
| Penyusunan | Klien membuat draf di Client Area, melengkapi kriteria, lalu mengajukan review. | Draf hanya tersedia untuk tim yang berwenang. |
| Verifikasi dan publikasi | Superadmin memeriksa pengajuan. “Minta revisi” mengirim catatan ke klien. “Setujui dan terbitkan” membuat versi yang disetujui muncul di katalog. | Event langsung bisa ditemukan. Bila penjualan belum dibuka, tombol menunjukkan waktu buka. |
| War tiket | Saat jadwal pendaftaran tiba, server membuka kuota tiap kategori. Tiket gratis dikonfirmasi setelah kuota diperoleh. Untuk tiket berbayar, peserta membayar melalui QRIS event dan mengunggah bukti. | Gratis: “Terdaftar”. Berbayar: “Menunggu pembayaran” lalu “Bukti sedang diperiksa”. |
| Tiket terkonfirmasi | Petugas keuangan klien memeriksa bukti dan mencocokkannya dengan transaksi masuk. Setelah disetujui, sistem mengirim email **berisi QR pengambilan race pack**, BIB, lokasi, dan jadwal RPC. Jalur gratis mengirim email pada saat konfirmasi kuota. | QR juga tersedia di Tiket. Peserta dapat menunjukkan email saat datang. |
| Hari pengambilan RPC | Petugas memeriksa QR dan mengonfirmasi serah terima. Stasiun BIB Check dapat menampilkan BIB peserta pada TV terpasang. | Tiket menampilkan status dan waktu pengambilan. |
| Hari utama | Peserta datang dan check-in secara manual atau berbasis lokasi di zona yang ditentukan. | Setelah tercatat, peserta melihat “Kehadiran tercatat” dan informasi acara. |
| Penutupan | Setelah sesi utama ditutup, paling lambat 12 jam dari waktu mulai, sistem menandai peserta yang memiliki check-in sah sebagai telah mengikuti acara. | “Kamu telah mengikuti acara ini. Foto akan tersedia pada [tanggal dan jam].” |
| Galeri publik | Pada waktu buka, publik dapat melihat foto terbit dari event tersebut, menyaring berdasarkan BIB, atau mencari kandidat foto lewat selfie opsional. | Buka dari halaman event tanpa login untuk galeri publik. Masuk ke tiket untuk fitur personal seperti favorit dan Wrapped. |

**Patokan waktu untuk pilot.** Usulan implementasi: batas 12 jam dihitung dari mulai sesi utama. Waktu buka galeri dihitung **48 jam dari penutupan resmi event**. Contoh: start 21 Januari pukul 06.00 WIB, tutup pukul 10.00 WIB, galeri buka 23 Januari pukul 10.00 WIB. Simpan waktu penutupan sekali di server dan tampilkan tanggal/jam absolut di aplikasi. Jika panitia belum menutup sesi, scheduler menutup pada batas 12 jam. Jalankan kembali pekerjaan yang terlewat setelah server pulih menggunakan waktu penutupan yang semestinya.

### Client Area dan Superadmin Area

- **Client Area → Event saya → Buat event.** Form bertahap berisi identitas penyelenggara, nama dan sampul acara, venue, zona waktu, kontak, kategori dan kuota, tanggal buka/tutup pendaftaran, harga atau gratis, QRIS dan penerima untuk kategori berbayar, lokasi/jadwal RPC, waktu sesi utama, titik dan radius check-in, jadwal galeri, serta kebijakan publikasi foto. Validasi urutan waktu, kelengkapan kategori dan total kuota. Draf dapat disimpan sebagian.
- **Superadmin Area → Pengajuan event.** Periksa ringkasan dan pratinjau layar peserta. Catat reviewer, versi, waktu, dan alasan revisi. Perubahan substansial pada event terbit, misalnya harga, QRIS, atau tanggal, diajukan sebagai revisi. Publik membaca versi terakhir yang disetujui sampai revisi diterbitkan.
- **Client Area → pilih event.** Menu operasional mencakup Registrasi & QRIS, Race Pack, TV System → BIB Check, Check-in, Galeri, dan Arsip. Petugas keuangan, petugas meja, dan kurator mendapat akses sesuai penugasan. Superadmin menangani kelayakan event, sedangkan pemeriksaan pembayaran per peserta pada pilot didelegasikan ke petugas keuangan klien.

### Tiket gratis, QRIS manual, dan kuota saat ramai

Hitung sisa kuota sebagai kapasitas dikurangi tiket terkonfirmasi dan reservasi aktif. Buat reservasi dalam transaksi database. Untuk gratis, selesaikan reservasi dan konfirmasi pada transaksi yang sama. Untuk QRIS manual, tampilkan nominal, identitas penerima, referensi pesanan, dan tenggat bayar sebelum peserta membayar. Bedakan **gambar QRIS untuk membayar** dari **QR tiket untuk mengambil race pack** melalui label tugas yang eksplisit.

Peserta mengunggah bukti sebelum tenggat. Bukti tepat waktu mengamankan slot selama menunggu review. Petugas menyetujui setelah mencocokkan uang masuk, atau meminta perbaikan dengan alasan dan tenggat baru. Reservasi tanpa bukti yang kedaluwarsa serta penolakan final melepas kuota sekali. Pembayaran terlambat setelah slot terlepas masuk antrean penyelesaian manual. Petugas mencatat keputusan sebelum mengirim konfirmasi. Bukti dan data transaksi hanya terlihat oleh peserta terkait dan petugas berwenang.

Tulis peristiwa pengiriman tiket bersama transaksi konfirmasi, lalu worker mengirim email setelah commit. Klik ganda atau percobaan ulang tidak membuat registrasi, BIB, atau tiket baru. Pengiriman ulang menggunakan tiket aktif yang sama. Bukti pembayaran yang baru diunggah belum memberikan akses QR RPC.

### Stasiun terpisah untuk BIB Check

1. Di browser TV atau komputer yang tersambung ke TV, buka **melaju.run/tvgateway**. Layar awal hanya menampilkan kode pemasangan sementara.
2. Operator login di **Client Area → pilih event → TV System → BIB Check → Hubungkan layar**, kemudian memasukkan **kode yang muncul di TV**. Setelah cocok, kedua perangkat menampilkan nama event dan status “Terhubung”.
3. Backend mengikat sesi perangkat ke satu event dan fungsi BIB Check. Kode pemasangan sekali pakai memiliki waktu kedaluwarsa. Operator dapat memutus atau memasangkan ulang perangkat dari Client Area.
4. Pada komputer stasiun, operator memilih kamera USB yang tersedia untuk membaca QR. Bila memakai scanner USB yang mengirim karakter, sediakan kolom input terfokus dan dukungan Enter. Sediakan pencarian BIB manual jika kamera tidak terdeteksi atau izin ditolak. Uji perangkat fisik pilot dan browser yang benar-benar dipakai.
5. Setelah scan valid, TV menampilkan BIB besar, nama tampilan, dan kategori seperti contoh referensi. Klien hanya menampilkan data yang disetujui untuk layar publik. Sesudah beberapa detik layar kembali ke “Siap memindai”. Scan dari event lain memberi pesan singkat dan membersihkan hasil sebelumnya.
6. BIB Check hanya mencari dan menampilkan identitas. Tindakan “Serahkan race pack” memerlukan konfirmasi petugas RPC. Kehadiran pada hari utama dicatat dalam aksi tersendiri. Ketika perangkat tersambung kembali, pulihkan event yang masih terpasang dan abaikan hasil scan yang kedaluwarsa.

### Check-in di lokasi, keikutsertaan, dan perilisan foto

Di Tiket, tombol “Check-in di lokasi” muncul selama jendela kehadiran event. Peserta boleh mengaktifkan deteksi otomatis saat halaman aktif. Minta izin lokasi, periksa kesegaran dan akurasi pembacaan, lalu validasi jarak terhadap zona check-in pada server. Simpan waktu, metode dan hasil validasi minimum. Bila akurasi buruk, izin ditolak, koneksi terputus, atau posisi berada di luar radius, tampilkan tindakan yang sesuai, termasuk check-in manual oleh petugas di venue. Hindari menjanjikan deteksi saat WebView ditutup. Satu registrasi memiliki satu kehadiran aktif per event.

Pada saat penutupan, status “Telah mengikuti” diberikan kepada registrasi dengan kehadiran sah. Kepemilikan tiket atau pengambilan race pack saja belum membuktikan kehadiran di hari utama. Panitia dapat mengoreksi kehadiran dengan alasan tercatat. Status ini menyatakan partisipasi acara. Waktu finis individu memerlukan bukti terpisah.

Sebelum waktu publikasi, halaman event menampilkan jadwal rilis. Backend menahan akses publik ke thumbnail, pencarian, preview dan unduhan hingga waktunya. Pada saat buka, hanya foto yang telah dikurasi dan diizinkan untuk publik yang tampil. Jika belum ada foto siap, tampilkan “Galeri dibuka, foto sedang disiapkan” dan tambahkan batch berikutnya saat terbit. Filter BIB hanya mencari dalam event aktif. Pencarian selfie membutuhkan persetujuan pengguna dan koleksi event yang memang diizinkan untuk pencocokan. Jelaskan penggunaan serta masa simpan selfie, sediakan cara menghapusnya, dan batasi hasil pada foto yang sudah boleh dilihat. Hasil adalah kandidat yang dapat dikoreksi, tanpa mengungkap identitas orang lain. Filter BIB tetap tersedia saat pencarian AI belum siap.

### Fase komunitas

Twibbon ditunda untuk fase komunitas. Konsep berikutnya ialah feed visual bergaya Instagram. Pada rilis acara ini, menu, CTA, rute aktif, dan pengujian peserta berfokus pada event, tiket, kehadiran, foto, dan Wrapped.

## 1. Mengapa hasil sebelumnya terasa seperti website

| Yang terlihat pada screenshot | Dampaknya untuk peserta | Keputusan untuk versi ini |
|---|---|---|
| Judul “Satu sistem untuk fun run lokal” dan paragraf tentang infrastruktur B2B mengambil hampir seluruh layar pertama. | Peserta harus membaca penawaran untuk instansi sebelum tahu acara apa yang bisa diikuti. | Buka di Jelajah. Beri satu event unggulan dengan foto, tanggal, kota, kategori, dan tombol “Lihat event”. Tautan dari undangan langsung membuka detail event terkait. |
| Navigasi horizontal memuat Event, Daftar, Tiket, Galeri Foto, Twibbon, Wrapped, Display TV, login, dan Menu sekaligus. | Peserta diminta memahami struktur sistem. Beberapa label bahkan terpecah menjadi dua baris di desktop. | Tiga tab bawah untuk tujuan yang sering dikunjungi. Pengambilan foto dan Wrapped mengikuti konteks event. Petugas dan TV punya alamat masuk sendiri. |
| Kartu BIB 5101 berisi kuota database, jumlah foto sampel, serta versi rute. | Saat antre di meja race pack, yang dibutuhkan peserta adalah QR, BIB, dan status pengambilan. | Bawa BIB ke layar Tiket. Pindahkan kuota ke detail kategori, versi rute ke peta, dan progres batch ke konsol kurator. |
| Header memakai teks domain dan tombol oranye di latar gelap. | Identitas ikon m. dan wordmark melaju dari desain awal hilang pada layar yang paling sering dilihat. | Gunakan aset logo asli, navy, kobalt, dan foto lari. Layar gelap punya fungsi khusus, misalnya menonjolkan tiket atau foto Wrapped. |

**Ukuran keberhasilan desain:** peserta yang sudah terdaftar dapat membuka QR dari tab Tiket tanpa mencari di menu. Peserta baru dapat melihat tanggal, lokasi, kategori, dan jalur daftar dari event yang mereka pilih.

## 2. Perilaku layar dan aturan desktop

| Lingkungan | Bentuk aplikasi | Perilaku |
|---|---|---|
| HP Android atau iPhone, termasuk layar yang lebih tinggi dari 9:16 | Lebar penuh dan tinggi ruang yang tersedia. Ikuti safe area, keyboard, serta rotasi. | Satu layar aktif, satu area gulir utama, bar atas ringkas, aksi utama dekat ibu jari. |
| Browser desktop, mulai 900 CSS px untuk pilot | Satu panel potret 9:16 di kanan atas, jarak 24 px dari atas dan kanan. Lebar maksimum 405 px. Tinggi menyesuaikan jendela. | Navigasi, modal, toast, pencarian, dan Wrapped tinggal di dalam panel. Area kiri kosong. Roda mouse menggulir isi panel. |
| Tablet atau jendela sempit | Gunakan mode penuh di bawah breakpoint. Host aplikasi di tablet dapat meminta mode WebView penuh secara eksplisit. | Perubahan ukuran mempertahankan event, layar aktif, dan isian yang sedang dikerjakan. |
| TV acara dan konsol petugas | URL serta layout tersendiri. Display TV memakai layar penuh horizontal. | Ketentuan panel 9:16 berlaku untuk aplikasi peserta. |

**Contoh geometri.** Di desktop 1440 × 900, panel berukuran 405 × 720 dengan titik kiri atas (1011, 24). Di 1366 × 768, ukuran itu juga muat. Di 1280 × 640, panel mengecil menjadi 333 × 592. Di HP 390 × 844, aplikasi memakai 390 × 844 sebelum memperhitungkan area aman internal. Angka ini mengukur viewport browser dalam CSS px.

### Kerangka CSS untuk shell peserta

Gunakan satu pohon komponen. Bar atas, konten, dan bar bawah menjadi tiga baris di dalam shell. Letakkan tujuan portal dialog di dalam shell agar sheet dan backdrop hanya menutupi aplikasi. Setiap dialog memiliki label, mengembalikan fokus ke pemicu saat ditutup, dan mendukung tombol Kembali.

```css
* { box-sizing: border-box; }
body { margin: 0; background: #eef1f5; }
.participant-stage {
  height: 100vh;
  height: 100dvh;
  display: grid;
}
.participant-app {
  position: relative;
  isolation: isolate;
  width: 100%;
  height: 100%;
  min-height: 0;
  overflow: hidden;
  display: grid;
  grid-template-rows: auto minmax(0, 1fr) auto;
  background: #fff;
}
.app-header { padding-top: env(safe-area-inset-top, 0px); }
.app-main { min-height: 0; overflow-y: auto; overscroll-behavior: contain; }
.app-actions { padding-bottom: env(safe-area-inset-bottom, 0px); }
.app-overlay { position: absolute; inset: 0; z-index: 10; }
@media (min-width: 900px) {
  .participant-stage:not([data-host="webview"]) {
    padding: 24px;
    align-items: start;
    justify-items: end;
  }
  .participant-stage:not([data-host="webview"]) .participant-app {
    width: min(405px, calc(56.25vh - 27px));
    width: min(405px, calc(56.25dvh - 27px));
    height: auto;
    aspect-ratio: 9 / 16;
    border-radius: 20px;
    box-shadow: 0 8px 32px rgb(12 26 58 / 10%);
  }
}
```

Render header, main, dan footer sebagai tiga anak grid eksplisit, termasuk saat footer disembunyikan. Terapkan padding kiri/kanan safe area saat perangkat diputar. Gunakan meta viewport dengan width=device-width, initial-scale=1, viewport-fit=cover. Biarkan zoom pengguna aktif. Saat keyboard terbuka, pastikan field dan langkah berikutnya bisa digulir ke area terlihat. Jika host menyediakan konfigurasi resize viewport, uji konfigurasi itu pada perangkat fisik.

## 3. Navigasi, bahasa visual, dan interaksi

**Tab bawah:** Jelajah · Tiket · Profil. Satu tap membuka tab, label aktif selalu terbaca. Detail event, formulir, dan foto punya tombol kembali di kiri atas. Saat pengguna kembali dari detail foto, pulihkan posisi grid. Saat kembali dari detail event, pulihkan filter kota dan jarak. Layar QR serta pemutar Wrapped punya tombol tutup sendiri. Tautan langsung yang dibuka dari luar menyediakan jalan kembali ke tiket atau detail event meski riwayat browser kosong.

**Dynamic logo melaju.run.** Nama produk ditulis melaju.run. Ikon m. dan wordmark melaju adalah aset visual resmi. Siluet ikon dapat menjadi mask foto, crop besar pada kartu tiket, pola latar, atau transisi Wrapped. Jaga kontur dan posisi titik pada logo utama. Beri QR ruang putih utuh dan tempatkan motif di luar kode. Pada TV, beri nomor BIB kontras tertinggi.

**Identitas.** Pakai file “melaju logo.webp” untuk ikon m. dan “2melaju logo.webp” untuk lockup sesuai varian aset yang tersedia. Periksa transparansi dan kontras pada latar yang dipakai. Pertahankan proporsi logo. Mulai dengan navy #101A42, kobalt #1554F5, permukaan #FFFFFF, latar sekunder #F2F5F9. Lime boleh menandai start pada peta. Pasangkan warna status dengan teks seperti “Sudah diambil”. Tema sponsor mengubah aksen event melalui token. Keterbacaan QR, fokus, dan error mengikuti warna semantik aplikasi.

**Tipografi dan ruang.** Gunakan Barlow Condensed tebal miring untuk judul race dan angka BIB, serta Inter untuk informasi peserta. Rekomendasi awal untuk lebar 390 px: judul layar 28–32 px, isi 16 px, metadata 13–14 px, padding horizontal 20 px, sasaran sentuh 44–48 px. BIB boleh besar. Nama panjang membungkus. Foto tetap punya ruang fokus di wajah dan nomor dada. Pakai foto asli yang hak tayangnya tersedia, atau foto sintetis berlabel di data demo.

**Tiga referensi visual diterjemahkan ke fungsi.** Tumpukan kartu biru di Jelajah menandai adanya event berikut. Peta detail menonjolkan rute, start, finis, dan water station seperti miniatur wilayah. Story pascaacara menggunakan foto selebar layar dan satu kalimat pendek. Gunakan teks dan kontrol HTML yang bisa disentuh, dipilih, serta dibaca pembaca layar.

**Gerak.** Mulai dari transisi layar 180–240 ms. Saat peserta memilih tiket, bentuk kartu boleh berlanjut ke layar QR. QR diam saat dipindai. Wrapped mendukung jeda, sebelumnya, berikutnya, ulang, dan reduced motion. Bersihkan timer saat layar ditutup. Beri tombol untuk setiap aksi swipe.

## 4. Spesifikasi layar peserta

| Layar | Isi dan urutan tindakan | Kondisi yang perlu ditangani |
|---|---|---|
| Jelajah | Wordmark kecil → kota → filter kategori → foto event dengan tanggal → “Lihat event”. Jika ada tiket aktif, tampilkan pintasan “Buka tiket”. | Kota tanpa event menawarkan hapus filter. Kartu yang masih dimuat menggunakan placeholder dengan ukuran tetap. |
| Detail event | Nama, tanggal lokal, lokasi, kategori dan biaya → ringkasan rute → jadwal dan titik kumpul → tombol “Daftar 5K”. | Penuh atau ditutup mengganti tombol daftar dengan status. Rute yang belum terbit menampilkan titik kumpul resmi dan keterangan pembaruan. |
| Daftar | Pilih kategori → identitas minimum dan ukuran jersey bila diperlukan → persetujuan per tujuan → ringkasan → konfirmasi. | Tampilkan error di field terkait. Jaga isian saat kembali. Bila slot habis ketika dikirim, tawarkan kategori lain yang tersedia. |
| Konfirmasi dan akses ulang | Tiket gratis terkonfirmasi setelah memperoleh kuota. Pada tiket QRIS, tampilkan status review. Setelah konfirmasi, kirim email berisi QR RPC dan tampilkan “Buka tiket”. | Tampilkan alasan saat bukti perlu diperbaiki. Peserta terkonfirmasi bisa kirim ulang email. |
| Tiket dan mode scan | Kartu tiket memuat nama tampilan, kategori, BIB, status, jadwal, dan lokasi RPC. Satu tap “Tampilkan QR” membuka kode besar di bidang putih dengan area kosong di sekelilingnya. | QR kedaluwarsa dapat diperbarui. Jika jaringan putus, tampilkan BIB serta instruksi pengecekan manual. Setelah serah terima, tampilkan waktu dari server. |
| Rute dan hari H | Gambar rute, legenda, daftar fasilitas, titik start/finis, jadwal flag-off, kontak acara, dan tanggal revisi. | Sediakan versi teks saat gambar gagal dimuat. Tampilkan data dari versi rute yang telah diterbitkan panitia. |
| Galeri dan detail foto | Buka dari halaman event publik atau dari tiket → cari dalam event → grid thumbnail → preview → pilih favorit, unduh, atau laporkan salah cocok. | Bedakan batch masih diproses, hasil kosong, akses berakhir, dan koneksi gagal. Tampilkan tanggal penutupan galeri. |
| Kehadiran | Dari tiket, buka check-in lokasi saat sesi aktif atau minta petugas melakukan check-in manual. | Ketika lokasi belum akurat, tampilkan opsi coba lagi atau ke meja bantuan. |
| Run Wrapped | Pilih momen dari galeri → cerita personal → kartu akhir 9:16 → “Bagikan” atau “Simpan gambar”. | Peserta tanpa foto memperoleh kartu tipografi berbasis event dan BIB. Berbagi hanya setelah peserta menekan tombol. |
| Profil dan sertifikat | Nama tampilan, akses acara milik peserta, pengaturan izin foto, bantuan, keluar. Sertifikat tersedia menurut status yang disahkan. | Sertifikat partisipasi dan sertifikat finis memiliki syarat terpisah. Pemulihan sesi kembali ke layar tujuan. |

**Contoh data demo.** Gunakan “Solo Pagi Fun Run 2027”, Surakarta, kategori 5K, 21 Januari 2027, peserta sintetis Dira Putri, BIB **5101**. Nomor yang sama muncul di tiket, pencarian oleh petugas, relasi foto demo, dan kartu akhir. Tambahkan event kedua milik klien lain dengan BIB 5101 juga untuk menguji isolasi. Seed acara mendukung simulasi sebelum dan sesudah acara melalui konfigurasi demo. Status publikasi produksi mengikuti server.

## 5. Run Wrapped yang bisa benar-benar dibuat

| Scene | Komposisi | Asal data dan fallback |
|---|---|---|
| 1 · Pembuka | Foto vertikal, nama event, judul “Hari larimu, Dira.” | Nama tampilan dan event terdaftar. Gunakan artwork event bila foto personal belum tersedia. |
| 2 · Pilihan peserta | Foto favorit memenuhi layar. “Momen pilihanmu” dengan motif m. sebagai mask transisi. | Pilihan eksplisit peserta. Jika tidak ada pilihan, lewati scene atau tawarkan pilih foto. |
| 3 · Kartu akhir | BIB 5101 besar, nama, kategori 5K, tanggal, dan identitas acara. | Ambil dari registrasi. Tampilkan “Telah mengikuti” dari kehadiran yang sah setelah sesi ditutup. Gunakan kata “Finis” hanya jika ada verifikasi yang sesuai. |

Ekspor kartu akhir pada kanvas 1080 × 1920. Sisakan ruang atas/bawah yang cukup saat dipasang di Story. Kontrol aplikasi berada di luar komposisi ekspor. Jika host mendukung berbagi file, buka share sheet melalui gesture pengguna. Sediakan simpan atau unduh sebagai jalur kedua. Untuk pilot, template lokal sudah cukup. Kuis kepribadian bersifat sukarela. Bila ditambahkan, simpan pilihan peserta dan versi template agar cerita dapat dibuat ulang.

**Makna data:** 5K adalah kategori yang diikuti. Timer di TV mengukur waktu sejak flag-off. Pace, kilometer tercepat, waktu finis personal, dan peringkat hanya boleh muncul kelak bila sumber pengukurannya tersedia dan sah untuk peserta itu.

## 6. Perilaku WebView di perangkat asli

- **Riwayat.** Tombol Back Android menutup sheet, preview, atau QR terlebih dahulu, lalu kembali satu layar. Saat mencapai akar tab, serahkan tindakan keluar ke host. Tangani popstate dan aksi host melalui satu jalur agar satu tekanan tidak melompati dua layar.
- **Tautan.** Pertahankan deep link event, tiket, dan galeri saat aplikasi diluncurkan dingin. Setelah autentikasi, lanjutkan ke tujuan yang diizinkan. Buka tautan arah perjalanan, kontak, atau unduh eksternal memakai mekanisme yang didukung host.
- **File dan kamera.** Uji pemilih foto, kamera, penyimpanan foto, serta berbagi Wrapped di Android WebView dan iOS WKWebView. Gunakan deteksi kemampuan. Bila berbagi file tidak tersedia, tampilkan unduhan atau aksi simpan dari host. Sediakan input BIB manual untuk scanner.
- **Jaringan di venue.** Tampilan berisi data terakhir boleh menunjukkan waktu pembaruan. Keberhasilan daftar dan serah terima harus berasal dari server. Setelah timeout, baca status operasi yang sama sebelum mengulang. Tampilkan “Coba lagi” dekat aksi yang gagal.
- **Fokus dan interupsi.** Saat kembali dari pemilih foto, kamera, atau background, pertahankan konteks dan perbarui status pass. Jangan menjalankan ulang registrasi. Bersihkan tiket dan foto pribadi dari state lokal saat peserta keluar atau berganti akun.

## 7. Arsitektur full Laravel Rust

Gunakan framework **Laravel Rust** resmi untuk HTTP, validasi, sesi, otorisasi, model, migrasi, email, queue, dan testing. Laravel merilis beta pertama pada 1 Desember 2026. Dokumentasi 0.x menyatakan API dan konfigurasi prarilis dapat berubah. Kunci versi yang berhasil dibangun di Cargo.lock serta catat toolchain proyek. [Pengumuman Laravel Rust](https://laravel.com/blog/introducing-laravel-for-rust) · [Dokumentasi instalasi Rust](https://laravel.com/rust/docs/installation)

| Lapisan | Pilihan implementasi MELAJU |
|---|---|
| UI | Vue 3 + TypeScript, Inertia, Vite, custom CSS bertoken. Satu shell peserta untuk seluruh route. Build menghasilkan aset web untuk WebView dan browser. |
| Server | Handler, input terketik, kebijakan akses, transaksi, worker, dan email ditulis dalam Rust. Runtime rilis berupa binary Rust beserta aset frontend. Build dan deploy aplikasi ini tanpa PHP, Composer, Blade, atau PHP-FPM. |
| Transport | Inertia melayani navigasi dan form aplikasi. Endpoint JSON dipakai untuk status scan, pencarian foto, progres batch, dan kebutuhan host. Route mengembalikan hanya data yang dibutuhkan layar. |
| Data dan media | PostgreSQL sebagai pusat data event dan transaksi. File original serta varian disimpan di disk atau object storage sesuai kontrak. Queue Rust memisahkan email, thumbnail, dan ekspor agar ingest tidak menahan registrasi. |
| Sesi | WebView membuka satu origin HTTPS. Pakai sesi first-party, cookie aman, pemeriksaan CSRF untuk mutasi berbasis cookie, dan otorisasi di server. Tautan akses ditukar dengan sesi dan bisa kedaluwarsa atau dicabut. |
| Tema instansi | Event mengacu ke tenant, aset logo, palet, jadwal, kebijakan foto, serta masa galeri. Periksa hak pengguna dan lingkup event pada setiap pembacaan pribadi, penulisan, dan unduh. |

**Mulai proyek.** Periksa dulu apakah repo sudah memakai Laravel Rust dan baca petunjuk scaffold-nya. Untuk proyek baru, CLI resmi mendukung `laravel new melaju --rust`. Dokumentasi instalasi saat penyusunan menyebut Rust 1.99+, Node.js dan Git. Pilih Vue/Inertia untuk UI. Uji build frontend, `cargo check --locked`, dan `cargo test --locked` setelah lockfile dibuat. Catat versi nyata yang terpasang. [Instalasi dan build](https://laravel.com/rust/docs/installation)

**Jika demo lama memakai PHP.** Buat target Rust pada direktori atau branch terpisah. Inventarisasi rute aktif, skema, relasi BIB, tautan email/QR yang sudah beredar, dan lokasi media. Port satu perjalanan peserta dari awal sampai akhir. Uji dengan salinan data serta token demo sebelum mengganti entry point. Migrasi data harus dapat dijalankan ulang, merekonsiliasi jumlah dan relasi, serta menyediakan cara kembali ke versi sebelumnya. Simpan aset yang sudah disetujui.

## 8. Model data dan kontrak interaksi

| Kelompok | Data inti | Aturan bisnis |
|---|---|---|
| Instansi, event, kategori | Tenant, slug, status terbit, timezone, kapasitas, jadwal, versi rute | Identitas event membatasi kategori, BIB, media, dan petugas. |
| Registrasi dan race pass | ID peserta, event, kategori, status, BIB sebagai string, ukuran jersey, token per tujuan | Pasangan event–BIB unik. Kuota dan konfirmasi ditulis dalam satu transaksi. Nol di depan nomor tetap utuh. |
| Review event dan pembayaran | Versi pengajuan, status review, petugas, reservasi kuota, nominal, bukti privat, tenggat bayar, keputusan dan audit | Persetujuan event menerbitkan event. Persetujuan pembayaran mengonfirmasi satu registrasi dan memicu email tiket. |
| Perangkat dan kehadiran | Kode pairing berumur pendek, sesi perangkat terbatas per event, jendela check-in, metode, waktu hadir, waktu tutup aktual dan waktu buka galeri | Pairing, serah terima, check-in, dan penutupan memiliki catatan terpisah. |
| Pengambilan race pack | Registration ID, waktu serah, petugas, meja, jejak koreksi | Membaca QR membuka identitas minimum. Konfirmasi petugas menyimpan satu penyerahan aktif per registrasi. |
| Media dan izin | Batch, original, checksum, varian, relasi foto–BIB, status review, izin dan masa tayang | Foto grup boleh terkait ke beberapa BIB. Salah cocok dapat dicabut per relasi. Pengecekan akses juga berlaku saat unduh. |
| Wrapped, TV, arsip | Versi fakta dan scene, pilihan foto, flag-off server, antrean display berizin, manifest dan tanda terima | Perubahan izin memicu validasi ulang aset. Sapaan TV memakai identitas tampilan berizin. Arsip memiliki lingkup penerima yang jelas. |

Rancangan alamat berikut menjadi kontrak produk. Sesuaikan penamaan dengan konvensi scaffold sambil mempertahankan semantik operasi.

| Operasi | Bentuk permintaan | Hasil untuk UI |
|---|---|---|
| Buka event | GET /e/{slug} | Props terbit yang memuat detail event, kategori, kuota, jadwal, dan status daftar. |
| Daftar | POST /e/{slug}/registrations dengan kategori, field peserta, persetujuan, dan identitas permintaan | Setelah transaksi, arahkan ke konfirmasi. Pengiriman ulang identik memakai hasil lama. Konflik slot terakhir mengembalikan pilihan kategori. |
| Buka tiket dan QR | GET /me/tickets/{id} melalui sesi peserta | Hak pemilik dan status terkonfirmasi diperiksa, lalu kirim status, jadwal, BIB, dan token bertujuan RPC. BIB saja tidak cukup untuk membuka tiket privat. |
| Periksa dan serahkan | POST /ops/events/{id}/rpc/lookup lalu POST /ops/events/{id}/rpc/pickups | Lookup bersifat baca. Konfirmasi idempoten menangani dua petugas bersamaan. Scan ulang menunjukkan waktu penyerahan sebelumnya. |
| Buka foto | GET /api/events/{id}/photos dengan akses peserta dan cursor | Hanya varian terbit dan berizin. Unduhan memakai URL berumur pendek yang dapat diminta ulang. |
| Buat Wrapped | POST /api/events/{id}/wrapped dengan pilihan aset sendiri | Kembalikan scene siap tampil atau job ID. Polling status berhenti saat siap atau layar ditutup. |
| Pasangkan TV | GET /tvgateway untuk layar publik, POST /client/events/{id}/tv/pair untuk operator | TV menghasilkan kode, operator memasukkannya. Kode ditukar menjadi sesi display terbatas event. |
| Ajukan dan review | POST /client/events/{id}/submissions, POST /superadmin/submissions/{id}/decision | Hanya versi yang disetujui menjadi publik. |
| Unggah dan periksa bukti | POST /me/orders/{id}/proofs, POST /client/events/{id}/orders/{order}/decision | Persetujuan petugas pada order yang cocok menghasilkan satu konfirmasi dan email QR. |
| Kehadiran | POST /me/tickets/{id}/check-in atau POST /ops/events/{id}/attendance | Server mencatat metode dan waktu check-in sah sekali, dan mengembalikan status terbaru. |
| Arsip | POST /ops/events/{id}/exports dengan hak admin instansi | Job menghasilkan manifest, checksum, daftar kegagalan, dan status siap serah. |

Validasi input di server dan tampilkan pesan dekat field. Untuk endpoint JSON, gunakan 422 untuk field tidak valid, 409 untuk konflik bisnis, dan 401/403 sesuai status akses. Navigasi dan form Inertia mengikuti mekanisme redirect, error props, dan pemulihan sesi adaptornya. Operasi idempoten mengikat kunci ke pengguna, event, dan payload. Penggunaan ulang kunci dengan isi berbeda memicu konflik.

## 9. Operasional yang menopang UI peserta

**Panitia RPC.** Pilih event penugasan → pindai QR atau cari BIB → cek nama minimum dan ukuran jersey → tekan “Serahkan race pack”. Konfirmasi ulang mengembalikan hasil yang sudah tersimpan. Saat offline, gunakan pencatatan sesuai SOP panitia dan rekonsiliasi setelah tersambung. Bedakan status tertunda dari sukses.

**Mode timer hari H (opsional, terpisah dari BIB Check saat RPC).** Operator memilih sesi dan menjalankan countdown atau timer berdasarkan flag-off server. Scan sapaan membuat entri antrean terpisah dari penyerahan dan klaim finis. Setelah reconnect, ambil snapshot server dan abaikan sapaan yang kedaluwarsa.

**Fotografi gratis bagi peserta.** Fotografer menyerahkan batch, worker Rust memverifikasi file, membuat thumbnail dan varian, lalu kurator meninjau kecocokan BIB sebelum terbit. Simpan kegagalan per file dan lanjutkan dari output terverifikasi. Mulai dengan relasi BIB manual untuk demo. OCR menjadi bantuan kurator saat volume meningkat. Pencarian selfie merupakan opsi dengan izin dan retensi tersendiri. Mode pencarian BIB harus berfungsi mandiri.

**Penutupan event.** Admin instansi melihat masa aktif galeri dan status serah terima. Ekspor arsip dengan daftar isi, checksum, jumlah file terverifikasi, dan tanda terima. Perangkat fisik yang dibeli untuk klien diserahkan kepada klien. Opsi cloud berjangka mengikuti kesepakatan instansi. Penutupan galeri memakai layar status yang masih menyediakan kontak bantuan.

## 10. Urutan pengerjaan dan bukti penerimaan

1. **Bangun shell dan tiga layar nyata.** Kerjakan Jelajah, Detail event, dan Tiket terlebih dahulu. Gunakan satu event demo yang konsisten. Buktikan dengan screenshot HP dan desktop dari route yang sama serta rekaman singkat tap antarhalaman.
2. **Sambungkan registrasi sampai RPC.** Pasang model Rust, transaksi kuota, akses tiket, email, dan konfirmasi petugas. Uji slot terakhir dengan dua permintaan, submit ulang setelah timeout, serta dua petugas yang mengonfirmasi BIB sama.
3. **Selesaikan alur foto sampai Wrapped.** Siapkan batch contoh berizin, satu BIB dengan foto, satu BIB tanpa foto, dan satu batch parsial. Uji preview, salah cocok, fallback Wrapped, share atau unduh, serta akses setelah galeri ditutup.
4. **Lengkapi kebutuhan hari H dan instansi.** Uji rute, TV BIB Check, kehadiran, pembukaan galeri +48 jam, sertifikat, manifest arsip, serta pemisahan akses dua event dengan BIB yang sama. Verifikasi akses lama saat migrasi dari demo sebelumnya.

| Skenario penerimaan | Hasil yang harus dapat ditunjukkan |
|---|---|
| Desktop 1440 × 900 dan 1280 × 640 | Ukur bounding box shell. Rasio 9/16 dengan toleransi pembulatan 1 px, offset kanan dan atas 24 px. Dialog, tab, dan toast ada di panel. Area kiri hanya latar. |
| HP 360 × 800, 390 × 844, 430 × 932 | Aplikasi memenuhi viewport. Field terakhir dapat dicapai saat keyboard aktif. Konten dan tombol dapat dijangkau tanpa gulir horizontal. |
| Deep link dan tombol kembali | Buka tiket dari email, masuk bila perlu, tiba di tiket yang benar. Back dari foto kembali ke posisi grid. Refresh tidak mengubah event. |
| Koneksi lambat dan hilang | Tampilkan retry yang jelas. Registrasi serta penyerahan tercatat sekali. Kegagalan email dan ingest dapat dipulihkan secara terpisah. |
| Android WebView dan iOS WKWebView | Verifikasi unggah foto, scan atau input manual, simpan dan bagikan, safe area, serta kembali dari background. Tandai bila baru diuji lewat emulator atau browser. |
| Aksesibilitas | Fokus terlihat, dialog dapat ditutup dengan keyboard, status memiliki teks, font besar masih muat, reduced motion tetap menghasilkan cerita utuh. |
| Integritas produk | BIB yang sama muncul di pass, lookup petugas, dan foto terhubung. Kategori tidak diklaim sebagai jarak tempuh. Timer TV tidak menghasilkan waktu finis individu. |
| Build | Jalankan tes Rust dan build frontend dari lockfile, mulai binary rilis, lalu selesaikan alur demo. Catat kondisi uji serta integrasi yang masih disimulasikan. |

### Uji urutan event dari ujung ke ujung

- Draf A tidak muncul di Jelajah. Superadmin meminta revisi, klien memperbaiki, lalu persetujuan menerbitkan versi A sebelum jadwal war. Peserta menunggu sampai waktu buka.
- Perebutkan slot terakhir lewat dua sesi. Pastikan satu slot terpakai. Uji tiket gratis, QRIS menunggu, bukti ditolak, bukti tepat waktu yang menunggu review, reservasi habis, dan klik persetujuan ganda. Periksa isi email QR yang benar-benar diterima pada kotak uji.
- Buka /tvgateway di perangkat stasiun, masukkan kodenya di laptop klien, lalu uji dua event yang memakai BIB sama. Coba kode kedaluwarsa, kamera USB, input manual, putus koneksi dan pelepasan perangkat. Scan saja harus meninggalkan status RPC dan kehadiran sebagaimana sebelumnya.
- Check-in satu peserta, sisakan satu peserta lain yang hanya mengambil pack. Tutup event lebih awal, ulangi dengan sesi yang mencapai batas 12 jam. Hanya peserta dengan kehadiran sah memperoleh pesan partisipasi.
- Cek sebagai pengunjung sebelum, tepat pada, dan setelah +48 jam. Uji foto terbit, foto belum dikurasi, pencarian BIB lintas event, izin selfie ditolak, hasil kosong, dan publikasi batch terlambat. Pastikan peserta tetap dapat memakai filter BIB.

## Instruksi siap tempel ke Gemini

> Implementasikan MELAJU mengikuti dokumen ini. Mulai di aplikasi peserta. Di HP, tampilkan satu layar penuh dengan navigasi bawah. Di desktop, render komponen yang sama dalam panel interaktif 9:16 di pojok kanan atas, margin 24 px, area kiri polos. Halaman pertama adalah Jelajah atau detail event dari deep link. Hilangkan pola navbar pemasaran, paragraf B2B, dan dashboard statistik dari entry point peserta. Gunakan logo asli MELAJU dan event demo yang konsisten.
>
> Gunakan Laravel Rust resmi untuk seluruh backend serta Vue 3, TypeScript, dan Inertia untuk UI. Periksa repo dan versi scaffold sebelum mengubah kode. Jika basis lama menggunakan PHP, kerjakan migrasi terisolasi dan jaga data serta tautan peserta. Mulai dari event yang dibuat klien dan disetujui superadmin. Tunjukkan war tiket gratis dan QRIS manual hingga email QR diterima. Lanjutkan ke RPC dengan TV BIB Check berpasangan lewat /tvgateway, check-in hari utama, penutupan maksimal 12 jam, galeri publik setelah 48 jam, pencarian BIB/selfie, dan Wrapped. Tunda Twibbon sampai fase komunitas. Pakai ikon m. sebagai aset grafis dinamis. Sediakan bukti ukuran panel aktual, hasil uji HP dan desktop, serta daftar integrasi nyata dan simulasi. Hasil yang diterima adalah aplikasi yang bisa dinavigasi dan digunakan peserta.
