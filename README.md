# KABAR SDUBA v2.7.1 — Edisi Performa Tinggi & Multi-Server (STB / VPS / cPanel)

Pembaruan **v2.7.1** berfokus 100% pada efisiensi resource, kecepatan akses untuk ribuan pengunjung serentak, serta portabilitas lintas server **tanpa mengubah tampilan maupun fungsi apa pun dari v2.7**.

## Ringkasan Optimasi v2.7.1
1. **Cache RAM In-Memory 60 Detik (`src/state.rs`, `src/modules/mod.rs`)**: Menyimpan `school_profile` dan `site_settings` di RAM dengan *auto-invalidation* saat admin menyimpan perubahan — memangkas 2–3 query database pada setiap kunjungan halaman dan menghapus pembacaan ganda `school_profile`.
2. **Query Paralel `tokio::try_join!` & Pemangkasan Query Mubazir (`src/modules/public.rs`)**: Seluruh halaman publik multi-query dijalankan paralel dan 2 query tidak terpakai di beranda (`galleries`, `student_works`) dihapus.
3. **Header `Cache-Control` Otomatis (`src/lib.rs`)**: Halaman publik GET otomatis mengirim `public, max-age=30, s-maxage=120, stale-while-revalidate=300` (langsung ramah Cloudflare & microcache Nginx), aset `/static/` & `/media/` ter-cache 30 hari, sementara `/admin`, `/api`, `/kontak`, `/cari`, dan pengguna yang login selalu `no-store, private`.
4. **Ketahanan Database & Memori (`src/db.rs`, `src/state.rs`, `src/modules/auth.rs`, `migrations/0007_v2_7_1_perf_indexes.sql`)**: Menambahkan `acquire_timeout(5s)`, `idle_timeout(300s)`, `max_lifetime(1800s)`, default pool `2..8`, 8 indeks PostgreSQL pelengkap, batas `LIMIT` aman pada seluruh query publik, pembersihan otomatis `sessions` kedaluwarsa saat login, dan *hard cap* `rate_limiter` anti-OOM.
5. **Kecepatan Render Frontend**: Memindahkan Google Fonts Poppins dari `@import` di `style.css` ke `<link rel="preconnect">` di `<head>`, menambahkan `defer` pada script JS, serta `fetchpriority="high"` (Hero) dan `loading="lazy" decoding="async"` pada gambar bawah layar.
6. **Portabilitas Lintas Server (STB ARM64, VPS x86_64, cPanel/Apache/LiteSpeed/Nginx)**:
   - GitHub Actions otomatis mem-build **2 binary sekaligus**: `sdn2baderan-portal-arm64` (STB) dan `sdn2baderan-portal-x86_64` (VPS/cPanel).
   - Mode unduhan PDF universal (`DOWNLOAD_USE_X_ACCEL=false` bawaan) langsung mengalirkan PDF aman tanpa wajib konfigurasi khusus Nginx, namun tetap mendukung `DOWNLOAD_USE_X_ACCEL=true` untuk Nginx.
7. **Perbaikan Kompilasi `render_contact`**: Menyertakan perbaikan penuh `render_contact` di `src/modules/public.rs` (0 error, 0 warning).
