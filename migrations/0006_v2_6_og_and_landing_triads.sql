-- ============================================================================
-- MIGRATION 0006: KABAR SDUBA v2.6
-- 1. Kolom og_image_url untuk thumbnail Open Graph berwatermark (1200x630 JPEG)
-- 2. Pengaturan Penanda, Sub Judul & Keterangan untuk setiap bagian Landing Page
-- ============================================================================

ALTER TABLE news ADD COLUMN IF NOT EXISTS og_image_url VARCHAR(255) NOT NULL DEFAULT '';
ALTER TABLE galleries ADD COLUMN IF NOT EXISTS og_image_url VARCHAR(255) NOT NULL DEFAULT '';
ALTER TABLE achievements ADD COLUMN IF NOT EXISTS og_image_url VARCHAR(255) NOT NULL DEFAULT '';
ALTER TABLE student_works ADD COLUMN IF NOT EXISTS og_image_url VARCHAR(255) NOT NULL DEFAULT '';

INSERT INTO site_settings (key, value) VALUES
    ('sec_search_tag', 'Pencarian Cepat'),
    ('sec_search_title', 'Cari Informasi Sekolah'),
    ('sec_search_sub', 'Temukan berita, pengumuman, agenda, panduan SPMB, atau dokumen resmi dengan satu kata kunci.'),
    ('sec_stats_tag', 'Sekolah Dalam Angka'),
    ('sec_stats_title', 'Statistik & Data Warga Sekolah'),
    ('sec_stats_sub', 'Gambaran ringkas jumlah peserta didik, guru dan tendik, rombongan belajar, serta ekstrakurikuler.'),
    ('sec_info_tag', 'Papan Informasi'),
    ('sec_info_title', 'Pengumuman & Agenda Terdekat'),
    ('sec_info_sub', 'Informasi resmi terbaru dan jadwal kegiatan terdekat yang perlu diketahui orang tua dan siswa.'),
    ('sec_principal_tag', 'Sambutan Pimpinan'),
    ('sec_principal_title', 'Sambutan Kepala Sekolah'),
    ('sec_principal_sub', 'Pesan hangat serta arah visi pendidikan bagi seluruh warga sekolah dan masyarakat.'),
    ('sec_news_tag', 'Kabar Terkini'),
    ('sec_ach_tag', 'Rekam Prestasi & Karya'),
    ('sec_prog_tag', 'Program & Pembiasaan'),
    ('sec_gtk_tag', 'Pendidik & Tendik'),
    ('sec_gtk_sub', 'Pendidik dan tenaga kependidikan yang mendampingi tumbuh kembang peserta didik setiap hari.'),
    ('faq_tag', 'Pertanyaan Umum'),
    ('faq_sub', 'Jawaban singkat atas pertanyaan yang paling sering diajukan oleh calon wali murid dan masyarakat.')
ON CONFLICT (key) DO NOTHING;
