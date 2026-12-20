-- ============================================================================
-- MIGRATION 0004: KABAR SDUBA v2.2
-- 1. Tabel Layanan Digital Dinamis (school_services)
-- 2. Tabel Komentar Berita Termoderasi (news_comments)
-- 3. Pembaruan Alamat Resmi Sekolah (Jl. Argopuro No. 50 Tlogosari, Sumbermalang)
-- 4. Variasi Ilustrasi Bawaan Baru (aman untuk foto unggahan /media/*)
-- ============================================================================

CREATE TABLE IF NOT EXISTS school_services (
    id UUID PRIMARY KEY,
    title VARCHAR(160) NOT NULL,
    category VARCHAR(60) NOT NULL DEFAULT 'Layanan Sekolah',
    description TEXT NOT NULL DEFAULT '',
    url VARCHAR(255) NOT NULL,
    button_label VARCHAR(60) NOT NULL DEFAULT 'Buka Layanan',
    badge_tone VARCHAR(20) NOT NULL DEFAULT 'b-indigo',
    is_external BOOLEAN NOT NULL DEFAULT TRUE,
    sort_order INT NOT NULL DEFAULT 100,
    is_published BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_school_services_order ON school_services(is_published, sort_order, created_at);

INSERT INTO school_services (id, title, category, description, url, button_label, badge_tone, is_external, sort_order) VALUES
    ('01940000-0000-7000-8000-000000001401', 'SIMBA (Persuratan Digital)', 'Persuratan Resmi', 'Tata kelola surat masuk, surat keluar, dan verifikasi QR surat resmi sekolah.', 'https://surat.sdn2baderan.my.id', 'Buka SIMBA', 'b-indigo', TRUE, 1),
    ('01940000-0000-7000-8000-000000001402', 'Portal Tryout & Evaluasi', 'Evaluasi Belajar', 'Portal latihan soal, asesmen, dan pemetaan kesiapan belajar peserta didik.', 'https://tkasitubondo.my.id', 'Buka Portal', 'b-teal', TRUE, 2),
    ('01940000-0000-7000-8000-000000001403', 'Informasi SPMB', 'Penerimaan Murid', 'Panduan jalur Domisili, Afirmasi, Mutasi, syarat usia, dan jadwal daftar ulang.', '/spmb', 'Lihat Panduan', 'b-green', FALSE, 3),
    ('01940000-0000-7000-8000-000000001404', 'Pusat Unduhan Resmi', 'Arsip Publik', 'Unduh formulir SPMB, kalender pendidikan, dan surat edaran sekolah dalam format PDF.', '/unduhan', 'Buka Unduhan', 'b-amber', FALSE, 4),
    ('01940000-0000-7000-8000-000000001405', 'Hubungi Kami & Buku Tamu', 'Layanan Informasi', 'Kirim pertanyaan, saran, atau aspirasi kepada pihak sekolah secara termoderasi.', '/kontak', 'Kirim Pesan', 'b-gray', FALSE, 5)
ON CONFLICT (id) DO NOTHING;

CREATE TABLE IF NOT EXISTS news_comments (
    id UUID PRIMARY KEY,
    news_id UUID NOT NULL REFERENCES news(id) ON DELETE CASCADE,
    author_name VARCHAR(120) NOT NULL,
    author_role VARCHAR(80) NOT NULL DEFAULT 'Pembaca',
    comment_text TEXT NOT NULL,
    moderation_status VARCHAR(20) NOT NULL DEFAULT 'pending'
        CHECK (moderation_status IN ('pending', 'approved', 'spam', 'archived')),
    ip_hash CHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_news_comments_pub ON news_comments(news_id, moderation_status, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_news_comments_mod ON news_comments(moderation_status, created_at DESC);

-- Sinkronisasi alamat resmi sekolah pada profil (terpakai di Footer, Kontak, dan SPMB)
UPDATE school_profile
SET address = 'Jl. Argopuro No. 50 Tlogosari, Sumbermalang'
WHERE id = 1
  AND (address = '' OR address LIKE 'Desa Baderan%');

-- Variasi ilustrasi bawaan untuk data seed (tidak menyentuh foto asli di /media/*)
UPDATE news SET cover_url = '/static/img/illustrations/news-reporter.webp'
WHERE id = '01940000-0000-7000-8000-000000000701'
  AND cover_url LIKE '/static/img/illustrations/%';

UPDATE galleries SET cover_url = '/static/img/illustrations/gallery-camera.webp'
WHERE id = '01940000-0000-7000-8000-000000001102'
  AND cover_url LIKE '/static/img/illustrations/%';

UPDATE student_works SET media_url = '/static/img/illustrations/student-art.webp'
WHERE id IN ('01940000-0000-7000-8000-000000001201', '01940000-0000-7000-8000-000000001202')
  AND media_url LIKE '/static/img/illustrations/%';
