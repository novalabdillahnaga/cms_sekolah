# KABAR SDUBA v2.7 — Portal Resmi Sekolah (White-Label Ready)

## Ringkasan Pembaruan v2.7
1. **Halaman Login 100% Responsif di Smartphone & Tablet**: Mengatasi aturan grid desktop `.ks-auth-full` yang menimpa breakpoint seluler; pada layar `<= 991.98px` otomatis beralih menjadi kartu login terpusat yang rapi dengan identitas sekolah ringkas, sedangkan di laptop tetap *full-bleed* tanpa card.
2. **Tombol Banner Judul Super Admin Sinkron dengan Tab Aktif di Smartphone**: Meningkatkan spesifisitas `.vx-page-banner .action-group.ks-banner-tab-acts:not(.active)` sehingga tombol dari tab tidak aktif tidak pernah ikut tampil di layar smartphone (mencakup Akademik, Profil & GTK, Pengaturan & Brand, dan Moderasi Pesan & Komentar).
3. **Perbaikan Penuh Open Graph (OG) Berwatermark untuk WA, Facebook, X & Telegram**:
   - Deteksi otomatis domain publik HTTPS (`resolve_public_base_url`) dari header Reverse Proxy / Cloudflare sehingga `og:image`, `og:url`, `canonical`, `sitemap.xml`, dan `rss.xml` selalu memakai domain publik meski `.env` lokal.
   - `og:image` dijamin JPEG/PNG (`<= 260 KB`, di bawah batas 300 KB WhatsApp) — foto `.webp` lama otomatis jatuh ke kartu OG `1200×630` JPEG berwatermark, lengkap dengan `prefix="og: https://ogp.me/ns#"`, `og:image:secure_url`, `og:image:type`, dan `itemprop="thumbnailUrl"`, plus pratinjau visual langsung di editor berita.
4. **Scrollbar Horizontal & Vertikal Ultra-Tipis & Smooth**: Mengatasi konflik `scrollbar-width: thin` pada Chrome/Edge 121+ sehingga scrollbar tampil ultra-tipis (`4px` halaman, `3px` tabel/sidebar/drawer/modal/textarea) membulat halus tanpa panah di mode terang maupun gelap.
5. **Audit Menyeluruh Zero-Error**: Perbaikan permanen query `achievements` di beranda (`og_image_url`), filter klik multi-status pada kartu statistik 4 kolom admin, `scroll-margin-top` agar tautan jangkar tidak tertutup navbar melayang, dan sanitasi JPEG lebih tangguh.
