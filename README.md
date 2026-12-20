# Portal Resmi SD Negeri 2 Baderan (v1.3 — 100% Vuexy + SIMBA UI Parity)

Website sekolah berbasis **Rust + Axum + SQLx + Askama + PostgreSQL** untuk **STB HG680P (RAM 2 GB, SD Card 32 GB)** melalui aaPanel + Supervisor + GitHub Actions ARM64 build.

## Pembaruan Utama v1.3
- **100% Vuexy Front Page (`landing-page.html` style)**: Floating Glass Navbar + Offcanvas Drawer (`<1200px`), Curved Mesh Gradient Hero, Program Unggulan, Kartu Team Arch GTK, Fun Facts Bordered KPI (1 baris 2 kolom di HP), FAQ Accordion interaktif, dan Rounded-Top Footer dengan aksen pastel biru.
- **100% Vuexy Vertical Menu Dashboard (`vertical-menu-template/index.html` style)**: Purple Gradient Analytics Hero Card, Publikasi Overview + thin progress bar, Sparkline Backup Card, Bar Chart SVG Distribusi Konten, Radial Ring UU PDP Tracker, Collapsible Sidebar + Kartu Akun Terintegrasi.
- **Standar UI SIMBA**: Light & Dark Mode toggle, tipografi Poppins + Public Sans (`13.25px`), SIMBA DataTable (pencarian + filter 2 kolom simetris di mobile + pagination + scroll horizontal), dan popup konfirmasi Vuexy SweetAlert bawaan (tanpa CDN).
- **9 Ilustrasi Karakter Flat Design Vuexy WebP Tersemat**: Sudah terkompresi ringan (~556 KB total) di `static/img/illustrations/` dan otomatis dimigrasikan melalui `0003_v1_3_vuexy_illustrations.sql` tanpa menimpa foto upload `/media/*`.
- **Perbaikan Kompilasi Rust**: Seluruh 3 error kompilasi v1.2 (`public.rs` Content-Disposition, `models.rs` `Borrow<Uuid>`, `news_form.html` tanpa `&`) sudah diperbaiki dan diaudit penuh.
