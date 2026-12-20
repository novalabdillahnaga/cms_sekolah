# KABAR SDUBA v2.0 — Portal Resmi SD Negeri 2 Baderan
*Kanal Aktivitas, Berita, Agenda, dan Rekam Prestasi SD Negeri 2 Baderan*

Dibangun dengan **Rust + Axum + SQLx + Askama + PostgreSQL** yang super ringan untuk **STB HG680P (RAM 2 GB)** dan mengadopsi **100% tampilan, tipografi Poppins, komponen UI, SweetAlert, tabel, impor massal, ekspor Excel/CSV, serta aksi massal (bulk-bar) dari SIMBA v6.3**.

## Ringkasan Pembaruan v2.0
1. **Branding & Logo KABAR SDUBA**: Monogram vektor **KS** (`/static/img/logo-kabar-sduba.webp` & `favicon-ks.png`) tersemat di navbar publik, halaman login, sidebar admin, dan footer.
2. **100% CSS & Engine SIMBA v6.3**: Menggunakan langsung `static/css/style.css` (100% font **Poppins**, Light & Dark Mode) dan `static/js/swalVuexy.js` milik SIMBA v6.3 tanpa font campuran.
3. **Landing Page & Split Login Cover Identik SIMBA**: `landing-shell`, `landing-nav`, `landing-hero` dengan `hero-showcase` & `hero-float-badge`, `verify-banner-card`, `feature-grid`, `funfacts-grid`, `faq-list`, `landing-cta-banner`, `landing-footer`, serta `auth-cover-shell`.
4. **Dashboard Analitik 3 Baris & Sidebar SIMBA**: `vx-hero-card`, Kartu VS (`vx-vs-grid`), `renderGreenAreaSpark`, `renderVuexyEarnBars`, `renderVuexyDashedGauge`, kartu akun + Sign Out menyatu di bawah sidebar, pintasan cepat `ddShortcuts`, dan pencarian cepat `Ctrl+/`.
5. **Impor Massal (.xlsx & .csv), Ekspor Excel (.xls berkop) / CSV & Bulk Delete**: Tersedia untuk GTK, Fasilitas, Prestasi (dengan proteksi otomatis UU PDP Pasal 25), Agenda, Kalender Pendidikan, Pengguna, serta ekspor lengkap untuk Berita, Pengumuman, Karya Siswa, Unduhan, Pesan, dan Audit Trail.

## Cara Update di GitHub & aaPanel
1. Ekstrak `sdn2baderan-portal-v2.0-simba.zip`, unggah ke repositori GitHub, tunggu **Actions** selesai (hijau), lalu unduh binary ARM64 `sdn2baderan-portal`.
2. Di aaPanel (`/www/wwwroot/sdn2baderan.my.id`), klik **Stop** di Supervisor, **jangan hapus `.env` dan `uploads/`**.
3. Hapus folder `static/` lama lalu unggah folder `static/` baru dari ZIP v2.0, timpa binary `sdn2baderan-portal` (permission `755`), lalu klik **Start** di Supervisor dan tekan `Ctrl + Shift + R` di browser.
