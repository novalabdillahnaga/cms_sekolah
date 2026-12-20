# Portal Resmi SD Negeri 2 Baderan (v1.2 — Rust + 100% Vuexy Modernist)

Website sekolah berbasis **Rust + Axum + SQLx + Askama + PostgreSQL** yang dirancang khusus untuk **STB HG680P (RAM 2 GB, SD Card 32 GB)** via aaPanel + Supervisor + GitHub Actions ARM64 build.

## Ringkasan Update v1.2
- **Kode Bersih**: Bebas binary lama, `.env` rahasia, folder kosong, dan skrip CLI tak terpakai.
- **100% Modul Blueprint Lengkap**: 16 halaman publik (termasuk `/layanan`, SPMB, pencarian FTS, pagination berita, filter prestasi) & 14 modul CMS admin lengkap (CRUD Berita + Kategori + Revisi, Pengumuman, Agenda, Galeri & Foto Album, Prestasi & Karya Siswa dengan gerbang UU PDP Pasal 25, Akademik/Program/Ekskul/Kalender, Profil/GTK/Fasilitas, SPMB, Pusat Unduhan PDF, Moderasi Pesan, Pengaturan SEO & RBAC/Ganti Password, Log Audit).
- **100% Vuexy Smooth Modernist UI**: Tipografi Public Sans + Poppins ukuran compact profesional (`13.25px`), dropdown navigasi halus, sidebar admin berikon Tabler flat, dan 13 ilustrasi karakter vektor flat transparan di seluruh area gambar awal.

## Cara Update di Server aaPanel
1. Upload isi repositori ini ke GitHub → tunggu tab **Actions** selesai → unduh artifact `sdn2baderan-portal-arm64`.
2. Di aaPanel (`/www/wwwroot/sdn2baderan.my.id`), **jangan hapus `.env` dan `uploads/`**.
3. Timpa folder `static/` (berisi CSS baru dan `static/img/vectors/`) dan timpa file binary `sdn2baderan-portal` (permission `755`).
4. Klik **Restart** pada `sdn2baderan-portal` di **Supervisor**. Migrasi `0002` otomatis berjalan aman tanpa mengganggu data sebelumnya.
