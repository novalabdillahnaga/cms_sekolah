-- ============================================================================
-- MIGRATION 0005: White-Label Brand, Logo, Landing Copy, FAQ & CTA (v2.5)
-- Seluruh teks, brand, logo, FAQ, dan tombol beranda dapat diubah dari Pengaturan
-- agar siap digunakan oleh sekolah / lembaga pendidikan mana pun.
-- ============================================================================

INSERT INTO site_settings (key, value) VALUES
    ('brand_name', 'KABAR SDUBA'),
    ('brand_tagline', 'Kanal Aktivitas, Berita, Agenda, dan Rekam Prestasi'),
    ('brand_logo_url', '/static/img/logo-kabar-sduba.webp'),
    ('school_logo_url', '/static/img/logo-sekolah.png'),
    ('favicon_url', '/static/img/favicon-ks.png'),
    ('footer_copyright', '2026'),
    ('footer_note', 'Portal Informasi Sekolah'),
    ('nav_cta_label', 'SPMB'),
    ('nav_cta_url', '/spmb'),
    ('hero_cta1_label', 'Panduan SPMB'),
    ('hero_cta1_url', '/spmb'),
    ('hero_cta2_label', 'Jelajahi Berita'),
    ('hero_cta2_url', '/berita'),
    ('hero_cta3_label', 'Layanan Sekolah'),
    ('hero_cta3_url', '/layanan'),
    ('hero_badge_right_sub', 'SPMB Tanpa Tes Calistung'),
    ('sec_news_title', 'Berita & Aktivitas Sekolah'),
    ('sec_news_sub', 'Kabar kegiatan dan dokumentasi terbaru di lingkungan sekolah.'),
    ('sec_prog_title', 'Program Unggulan & Pembiasaan'),
    ('sec_prog_sub', 'Pembiasaan harian yang menumbuhkan karakter santun, literasi, dan semangat belajar.'),
    ('sec_ach_title', 'Prestasi & Dokumentasi'),
    ('sec_ach_sub', 'Catatan capaian peserta didik, pendidik, dan lembaga.'),
    ('sec_gtk_title', 'Guru & Tenaga Kependidikan'),
    ('faq_title', 'Pertanyaan yang Sering Diajukan'),
    ('faq1_q', 'Apakah pendaftaran murid baru (SPMB) ada tes calistung?'),
    ('faq1_a', 'Tidak ada. Mengacu Permendikdasmen Nomor 3 Tahun 2025, penerimaan murid baru jenjang Sekolah Dasar dilaksanakan secara objektif dan transparan tanpa tes membaca, menulis, maupun berhitung.'),
    ('faq2_q', 'Apa saja jalur penerimaan pada SPMB di sekolah ini?'),
    ('faq2_a', 'Penerimaan dibuka melalui Jalur Domisili, Jalur Afirmasi (keluarga kurang mampu/disabilitas), dan Jalur Mutasi (perpindahan tugas orang tua/anak guru). Rincian syarat tersedia pada halaman Panduan SPMB.'),
    ('faq3_q', 'Bagaimana cara mengakses layanan persuratan digital sekolah?'),
    ('faq3_a', 'Layanan persuratan resmi dan verifikasi QR surat sekolah terhubung langsung melalui menu Layanan Digital atau tombol layanan pada portal ini.'),
    ('cta_tag', 'Layanan Sekolah'),
    ('cta_title', 'Layanan Informasi & Persuratan'),
    ('cta_desc', 'Akses persuratan digital, portal evaluasi, pusat unduhan, dan kontak sekolah dari satu halaman.'),
    ('cta_btn1_label', 'Buka SIMBA Persuratan'),
    ('cta_btn1_url', 'https://surat.sdn2baderan.my.id')
ON CONFLICT (key) DO NOTHING;
