-- ============================================================================
-- MIGRATION 0001: Skema Lengkap Website Resmi SDN 2 Baderan (Blueprint v1.1)
-- Standar: UUIDv7 (generated di Rust), TIMESTAMPTZ, TSVECTOR FTS, UU PDP Gate
-- ============================================================================

-- 1. AUTH & RBAC
CREATE TABLE IF NOT EXISTS roles (
    id UUID PRIMARY KEY,
    code VARCHAR(40) NOT NULL UNIQUE,
    name VARCHAR(80) NOT NULL,
    description TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS permissions (
    id UUID PRIMARY KEY,
    code VARCHAR(80) NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS role_permissions (
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    PRIMARY KEY (role_id, permission_id)
);

CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    full_name VARCHAR(120) NOT NULL,
    email VARCHAR(160) NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role_code VARCHAR(40) NOT NULL DEFAULT 'editor',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    last_login_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS user_roles (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, role_id)
);

CREATE TABLE IF NOT EXISTS sessions (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash CHAR(64) NOT NULL UNIQUE,
    csrf_token CHAR(64) NOT NULL,
    ip_hash CHAR(64),
    user_agent VARCHAR(255),
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id);
CREATE INDEX IF NOT EXISTS idx_sessions_expires ON sessions(expires_at);

-- 2. MEDIA STORAGE METADATA
CREATE TABLE IF NOT EXISTS media_files (
    id UUID PRIMARY KEY,
    original_name VARCHAR(255) NOT NULL,
    storage_rel_path VARCHAR(255) NOT NULL UNIQUE,
    thumb_rel_path VARCHAR(255),
    mime_type VARCHAR(100) NOT NULL,
    file_size_bytes BIGINT NOT NULL,
    width INT,
    height INT,
    alt_text VARCHAR(255) NOT NULL DEFAULT '',
    visibility VARCHAR(20) NOT NULL DEFAULT 'public' CHECK (visibility IN ('public', 'protected')),
    uploaded_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3. PROFIL SEKOLAH, GTK & FASILITAS
CREATE TABLE IF NOT EXISTS school_profile (
    id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    school_name VARCHAR(160) NOT NULL,
    npsn VARCHAR(32) NOT NULL DEFAULT '',
    accreditation VARCHAR(40) NOT NULL DEFAULT 'Terakreditasi B',
    tagline VARCHAR(255) NOT NULL DEFAULT '',
    hero_title VARCHAR(200) NOT NULL DEFAULT '',
    hero_subtitle TEXT NOT NULL DEFAULT '',
    hero_image_url VARCHAR(255) NOT NULL DEFAULT '',
    principal_name VARCHAR(120) NOT NULL DEFAULT '',
    principal_photo_url VARCHAR(255) NOT NULL DEFAULT '',
    principal_message TEXT NOT NULL DEFAULT '',
    history_html TEXT NOT NULL DEFAULT '',
    vision TEXT NOT NULL DEFAULT '',
    mission_html TEXT NOT NULL DEFAULT '',
    goals_html TEXT NOT NULL DEFAULT '',
    org_structure_url VARCHAR(255) NOT NULL DEFAULT '',
    students_count INT NOT NULL DEFAULT 0,
    teachers_count INT NOT NULL DEFAULT 0,
    classes_count INT NOT NULL DEFAULT 6,
    extracurriculars_count INT NOT NULL DEFAULT 0,
    address TEXT NOT NULL DEFAULT '',
    phone VARCHAR(40) NOT NULL DEFAULT '',
    whatsapp VARCHAR(40) NOT NULL DEFAULT '',
    email VARCHAR(160) NOT NULL DEFAULT '',
    maps_embed_url TEXT NOT NULL DEFAULT '',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS teachers (
    id UUID PRIMARY KEY,
    full_name VARCHAR(120) NOT NULL,
    position VARCHAR(120) NOT NULL,
    subject_or_duty VARCHAR(160) NOT NULL DEFAULT '',
    bio_short TEXT NOT NULL DEFAULT '',
    photo_url VARCHAR(255) NOT NULL DEFAULT '',
    sort_order INT NOT NULL DEFAULT 100,
    is_published BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_teachers_order ON teachers(is_published, sort_order, full_name);

CREATE TABLE IF NOT EXISTS facilities (
    id UUID PRIMARY KEY,
    name VARCHAR(140) NOT NULL,
    category VARCHAR(60) NOT NULL DEFAULT 'Ruang Belajar',
    description TEXT NOT NULL DEFAULT '',
    condition_label VARCHAR(40) NOT NULL DEFAULT 'Baik',
    photo_url VARCHAR(255) NOT NULL DEFAULT '',
    sort_order INT NOT NULL DEFAULT 100,
    is_published BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 4. HALAMAN DINAMIS (TERMASUK SPMB)
CREATE TABLE IF NOT EXISTS pages (
    id UUID PRIMARY KEY,
    slug VARCHAR(120) NOT NULL UNIQUE,
    title VARCHAR(200) NOT NULL,
    subtitle VARCHAR(255) NOT NULL DEFAULT '',
    content_html TEXT NOT NULL,
    meta_title VARCHAR(180) NOT NULL DEFAULT '',
    meta_description VARCHAR(300) NOT NULL DEFAULT '',
    status VARCHAR(20) NOT NULL DEFAULT 'published' CHECK (status IN ('draft', 'published', 'archived')),
    updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 5. AKADEMIK (PROGRAM, EKSTRAKURIKULER, KALENDER)
CREATE TABLE IF NOT EXISTS programs (
    id UUID PRIMARY KEY,
    title VARCHAR(160) NOT NULL,
    category VARCHAR(60) NOT NULL DEFAULT 'Unggulan',
    summary TEXT NOT NULL DEFAULT '',
    schedule_info VARCHAR(140) NOT NULL DEFAULT '',
    sort_order INT NOT NULL DEFAULT 100,
    is_published BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS extracurriculars (
    id UUID PRIMARY KEY,
    name VARCHAR(140) NOT NULL,
    coach_name VARCHAR(120) NOT NULL DEFAULT '',
    schedule_text VARCHAR(140) NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    photo_url VARCHAR(255) NOT NULL DEFAULT '',
    is_published BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS academic_calendars (
    id UUID PRIMARY KEY,
    academic_year VARCHAR(20) NOT NULL DEFAULT '2026/2027',
    semester VARCHAR(20) NOT NULL DEFAULT 'Ganjil',
    title VARCHAR(180) NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    notes TEXT NOT NULL DEFAULT '',
    is_published BOOLEAN NOT NULL DEFAULT TRUE,
    CHECK (start_date <= end_date)
);

-- 6. BERITA, KATEGORI, TAG, REVISI & REDIRECT SLUG
CREATE TABLE IF NOT EXISTS news_categories (
    id UUID PRIMARY KEY,
    name VARCHAR(80) NOT NULL UNIQUE,
    slug VARCHAR(100) NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS tags (
    id UUID PRIMARY KEY,
    name VARCHAR(60) NOT NULL UNIQUE,
    slug VARCHAR(80) NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS news (
    id UUID PRIMARY KEY,
    title VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL UNIQUE,
    excerpt TEXT NOT NULL DEFAULT '',
    content_html TEXT NOT NULL,
    category_id UUID REFERENCES news_categories(id) ON DELETE SET NULL,
    cover_url VARCHAR(255) NOT NULL DEFAULT '',
    seo_title VARCHAR(180) NOT NULL DEFAULT '',
    seo_description VARCHAR(300) NOT NULL DEFAULT '',
    status VARCHAR(20) NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'review', 'published', 'archived')),
    is_featured BOOLEAN NOT NULL DEFAULT FALSE,
    published_at TIMESTAMPTZ,
    author_name VARCHAR(120) NOT NULL DEFAULT 'Tim Redaksi',
    created_by UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    search_vector TSVECTOR GENERATED ALWAYS AS (
        setweight(to_tsvector('simple', coalesce(title, '')), 'A') ||
        setweight(to_tsvector('simple', coalesce(excerpt, '')), 'B') ||
        setweight(to_tsvector('simple', coalesce(regexp_replace(content_html, '<[^>]+>', ' ', 'g'), '')), 'C')
    ) STORED
);
CREATE INDEX IF NOT EXISTS idx_news_pub ON news(status, published_at DESC);
CREATE INDEX IF NOT EXISTS idx_news_fts ON news USING GIN(search_vector);

CREATE TABLE IF NOT EXISTS news_tags (
    news_id UUID NOT NULL REFERENCES news(id) ON DELETE CASCADE,
    tag_id UUID NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (news_id, tag_id)
);

CREATE TABLE IF NOT EXISTS news_revisions (
    id UUID PRIMARY KEY,
    news_id UUID NOT NULL REFERENCES news(id) ON DELETE CASCADE,
    title VARCHAR(255) NOT NULL,
    excerpt TEXT NOT NULL DEFAULT '',
    content_html TEXT NOT NULL,
    edited_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_news_rev_news ON news_revisions(news_id, created_at DESC);

CREATE TABLE IF NOT EXISTS slug_redirects (
    id UUID PRIMARY KEY,
    entity_type VARCHAR(40) NOT NULL DEFAULT 'news',
    old_slug VARCHAR(255) NOT NULL,
    target_slug VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (entity_type, old_slug)
);

-- 7. PENGUMUMAN & AGENDA
CREATE TABLE IF NOT EXISTS announcements (
    id UUID PRIMARY KEY,
    title VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL UNIQUE,
    content_html TEXT NOT NULL,
    priority VARCHAR(20) NOT NULL DEFAULT 'normal' CHECK (priority IN ('normal', 'penting', 'mendesak')),
    is_pinned BOOLEAN NOT NULL DEFAULT FALSE,
    attachment_doc_id UUID,
    status VARCHAR(20) NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published', 'archived')),
    published_at TIMESTAMPTZ,
    expires_at TIMESTAMPTZ,
    created_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    search_vector TSVECTOR GENERATED ALWAYS AS (
        setweight(to_tsvector('simple', coalesce(title, '')), 'A') ||
        setweight(to_tsvector('simple', coalesce(regexp_replace(content_html, '<[^>]+>', ' ', 'g'), '')), 'B')
    ) STORED
);
CREATE INDEX IF NOT EXISTS idx_announcements_active ON announcements(status, is_pinned DESC, published_at DESC);
CREATE INDEX IF NOT EXISTS idx_announcements_fts ON announcements USING GIN(search_vector);

CREATE TABLE IF NOT EXISTS events (
    id UUID PRIMARY KEY,
    title VARCHAR(255) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    location VARCHAR(180) NOT NULL DEFAULT 'SDN 2 Baderan',
    category VARCHAR(60) NOT NULL DEFAULT 'Kegiatan Sekolah',
    start_at TIMESTAMPTZ NOT NULL,
    end_at TIMESTAMPTZ NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'published' CHECK (status IN ('draft', 'published', 'archived')),
    created_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (start_at < end_at),
    search_vector TSVECTOR GENERATED ALWAYS AS (
        setweight(to_tsvector('simple', coalesce(title, '')), 'A') ||
        setweight(to_tsvector('simple', coalesce(description, '')), 'B')
    ) STORED
);
CREATE INDEX IF NOT EXISTS idx_events_time ON events(status, start_at ASC);
CREATE INDEX IF NOT EXISTS idx_events_fts ON events USING GIN(search_vector);

-- 8. GALERI & FOTO (DENGAN GERBANG PRIVASI ANAK UU PDP PASAL 25)
CREATE TABLE IF NOT EXISTS galleries (
    id UUID PRIMARY KEY,
    title VARCHAR(200) NOT NULL,
    slug VARCHAR(220) NOT NULL UNIQUE,
    category VARCHAR(60) NOT NULL DEFAULT 'Kegiatan',
    description TEXT NOT NULL DEFAULT '',
    cover_url VARCHAR(255) NOT NULL DEFAULT '',
    video_embed_url VARCHAR(255) NOT NULL DEFAULT '',
    status VARCHAR(20) NOT NULL DEFAULT 'published' CHECK (status IN ('draft', 'published', 'archived')),
    published_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS gallery_images (
    id UUID PRIMARY KEY,
    gallery_id UUID NOT NULL REFERENCES galleries(id) ON DELETE CASCADE,
    image_url VARCHAR(255) NOT NULL,
    thumb_url VARCHAR(255) NOT NULL DEFAULT '',
    caption VARCHAR(255) NOT NULL DEFAULT '',
    alt_text VARCHAR(255) NOT NULL DEFAULT '',
    sort_order INT NOT NULL DEFAULT 100,
    consent_status VARCHAR(20) NOT NULL DEFAULT 'not_required'
        CHECK (consent_status IN ('not_required', 'pending', 'verified', 'revoked')),
    consent_reference VARCHAR(120) NOT NULL DEFAULT '',
    is_published BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (NOT (is_published = TRUE AND consent_status IN ('pending', 'revoked')))
);

-- 9. PRESTASI & KARYA SISWA (GERBANG PRIVASI ANAK UU PDP PASAL 25)
CREATE TABLE IF NOT EXISTS achievements (
    id UUID PRIMARY KEY,
    title VARCHAR(220) NOT NULL,
    recipient_label VARCHAR(160) NOT NULL,
    category VARCHAR(40) NOT NULL DEFAULT 'Peserta Didik' CHECK (category IN ('Peserta Didik', 'Guru', 'Sekolah')),
    competition_name VARCHAR(200) NOT NULL,
    level VARCHAR(40) NOT NULL DEFAULT 'Kecamatan',
    year INT NOT NULL,
    result_rank VARCHAR(80) NOT NULL DEFAULT 'Juara 1',
    photo_url VARCHAR(255) NOT NULL DEFAULT '',
    consent_status VARCHAR(20) NOT NULL DEFAULT 'pending'
        CHECK (consent_status IN ('not_required', 'pending', 'verified', 'revoked')),
    consent_reference VARCHAR(120) NOT NULL DEFAULT '',
    status VARCHAR(20) NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published', 'archived')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (
        NOT (
            status = 'published'
            AND category = 'Peserta Didik'
            AND consent_status <> 'verified'
        )
    )
);
CREATE INDEX IF NOT EXISTS idx_achievements_pub ON achievements(status, year DESC);

CREATE TABLE IF NOT EXISTS student_works (
    id UUID PRIMARY KEY,
    title VARCHAR(220) NOT NULL,
    category VARCHAR(60) NOT NULL DEFAULT 'Literasi',
    student_attribution VARCHAR(120) NOT NULL,
    class_label VARCHAR(40) NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    media_url VARCHAR(255) NOT NULL DEFAULT '',
    consent_status VARCHAR(20) NOT NULL DEFAULT 'pending'
        CHECK (consent_status IN ('pending', 'verified', 'revoked')),
    consent_reference VARCHAR(120) NOT NULL DEFAULT '',
    status VARCHAR(20) NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published', 'archived')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (NOT (status = 'published' AND consent_status <> 'verified'))
);

-- 10. PUSAT UNDUHAN (X-ACCEL-REDIRECT PROTECTED)
CREATE TABLE IF NOT EXISTS documents (
    id UUID PRIMARY KEY,
    title VARCHAR(220) NOT NULL,
    category VARCHAR(60) NOT NULL DEFAULT 'Umum',
    description TEXT NOT NULL DEFAULT '',
    doc_year INT NOT NULL DEFAULT 2026,
    file_ext VARCHAR(16) NOT NULL DEFAULT 'pdf',
    file_size_bytes BIGINT NOT NULL DEFAULT 0,
    storage_rel_path VARCHAR(255) NOT NULL,
    download_count BIGINT NOT NULL DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'published' CHECK (status IN ('draft', 'published', 'archived')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    search_vector TSVECTOR GENERATED ALWAYS AS (
        setweight(to_tsvector('simple', coalesce(title, '')), 'A') ||
        setweight(to_tsvector('simple', coalesce(description, '')), 'B')
    ) STORED
);
CREATE INDEX IF NOT EXISTS idx_documents_fts ON documents USING GIN(search_vector);

-- 11. BUKU TAMU / PESAN KONTAK TERMODERASI
CREATE TABLE IF NOT EXISTS contact_messages (
    id UUID PRIMARY KEY,
    sender_name VARCHAR(120) NOT NULL,
    sender_contact VARCHAR(160) NOT NULL DEFAULT '',
    subject VARCHAR(180) NOT NULL DEFAULT 'Pertanyaan Umum',
    message TEXT NOT NULL,
    privacy_consent BOOLEAN NOT NULL DEFAULT TRUE,
    moderation_status VARCHAR(20) NOT NULL DEFAULT 'pending'
        CHECK (moderation_status IN ('pending', 'approved', 'spam', 'archived')),
    admin_reply TEXT NOT NULL DEFAULT '',
    replied_at TIMESTAMPTZ,
    ip_hash CHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_contact_status ON contact_messages(moderation_status, created_at DESC);

-- 12. PENGATURAN SITUS & AUDIT LOG
CREATE TABLE IF NOT EXISTS site_settings (
    key VARCHAR(80) PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS audit_logs (
    id UUID PRIMARY KEY,
    actor_id UUID REFERENCES users(id) ON DELETE SET NULL,
    actor_label VARCHAR(120) NOT NULL DEFAULT 'system',
    action VARCHAR(80) NOT NULL,
    entity_type VARCHAR(60) NOT NULL,
    entity_id VARCHAR(80) NOT NULL DEFAULT '',
    summary VARCHAR(255) NOT NULL DEFAULT '',
    ip_hash CHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_audit_recent ON audit_logs(created_at DESC);

-- ============================================================================
-- SEED DATA AWAL SDN 2 BADERAN (IDEMPOTENT)
-- ============================================================================
INSERT INTO roles (id, code, name, description) VALUES
    ('01940000-0000-7000-8000-000000000001', 'super_admin', 'Super Admin', 'Akses penuh sistem, pengguna, dan pengaturan'),
    ('01940000-0000-7000-8000-000000000002', 'operator', 'Operator Sekolah', 'Kelola profil, SPMB, unduhan, galeri, dan moderasi'),
    ('01940000-0000-7000-8000-000000000003', 'editor', 'Editor Konten', 'Publikasi berita, pengumuman, agenda, dan prestasi'),
    ('01940000-0000-7000-8000-000000000004', 'kontributor', 'Kontributor Guru', 'Menulis draf berita dan karya siswa')
ON CONFLICT (code) DO NOTHING;

INSERT INTO school_profile (
    id, school_name, npsn, accreditation, tagline,
    hero_title, hero_subtitle, principal_name, principal_message,
    history_html, vision, mission_html, goals_html,
    students_count, teachers_count, classes_count, extracurriculars_count,
    address, phone, whatsapp, email
) VALUES (
    1,
    'SD Negeri 2 Baderan',
    '20522XXX',
    'Terakreditasi B',
    'Cerdas Berkarakter, Santun Berbudaya, Siap Menghadapi Masa Depan',
    'Membangun Generasi Pembelajar yang Tangguh, Jujur, dan Kreatif',
    'Portal resmi informasi, publikasi kegiatan, dokumentasi prestasi, dan layanan digital terpadu SD Negeri 2 Baderan bagi orang tua, peserta didik, dan masyarakat.',
    'Kepala SD Negeri 2 Baderan',
    'Selamat datang di portal resmi SD Negeri 2 Baderan. Website ini kami hadirkan sebagai jendela transparansi informasi, dokumentasi karya dan prestasi anak didik, serta ruang komunikasi hangat antara sekolah dan orang tua. Mari bersinergi menghadirkan pendidikan dasar yang aman, menyenangkan, dan bermakna.',
    '<p>SD Negeri 2 Baderan berdiri untuk melayani kebutuhan pendidikan dasar masyarakat Desa Baderan dan sekitarnya dengan komitmen kuat pada literasi, numerasi, serta pembentukan karakter mulia.</p>',
    'Terwujudnya peserta didik yang beriman, berakhlak mulia, cakap literasi-numerasi, kreatif, dan peduli lingkungan.',
    '<ul><li>Menyelenggarakan pembelajaran aktif, kontekstual, dan berpihak pada murid.</li><li>Membiasakan budaya santun, disiplin, dan gotong royong dalam keseharian sekolah.</li><li>Mengembangkan potensi bakat, seni, olahraga, dan literasi peserta didik secara terarah.</li><li>Mewujudkan tata kelola layanan sekolah yang transparan dan berbasis digital.</li></ul>',
    '<p>Menghasilkan lulusan sekolah dasar yang siap melanjutkan pendidikan jenjang berikutnya dengan fondasi karakter dan kompetensi dasar yang kuat.</p>',
    148, 12, 6, 5,
    'Desa Baderan, Kec. Sumbermalang, Kab. Situbondo, Jawa Timur',
    '(0338) 000000',
    '6281234567890',
    'info@sdn2baderan.sch.id'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO news_categories (id, name, slug) VALUES
    ('01940000-0000-7000-8000-000000000101', 'Kegiatan Sekolah', 'kegiatan-sekolah'),
    ('01940000-0000-7000-8000-000000000102', 'Prestasi', 'prestasi'),
    ('01940000-0000-7000-8000-000000000103', 'Literasi & Artikel', 'literasi-artikel'),
    ('01940000-0000-7000-8000-000000000104', 'Kesiswaan', 'kesiswaan')
ON CONFLICT (slug) DO NOTHING;

INSERT INTO pages (id, slug, title, subtitle, content_html, meta_title, meta_description, status) VALUES
(
    '01940000-0000-7000-8000-000000000201',
    'spmb',
    'Sistem Penerimaan Murid Baru (SPMB)',
    'Panduan lengkap pendaftaran murid baru SD Negeri 2 Baderan mengacu Permendikdasmen Nomor 3 Tahun 2025.',
    '<h3>Jalur Penerimaan SPMB SD</h3><p>Mengacu pada Permendikdasmen Nomor 3 Tahun 2025, penerimaan murid baru jenjang Sekolah Dasar dilaksanakan secara objektif, transparan, akuntabel, dan tanpa diskriminasi melalui jalur:</p><ul><li><strong>Jalur Domisili:</strong> Diperuntukkan bagi calon murid yang berdomisili di wilayah penerimaan sekolah.</li><li><strong>Jalur Afirmasi:</strong> Diperuntukkan bagi calon murid dari keluarga ekonomi tidak mampu dan penyandang disabilitas.</li><li><strong>Jalur Mutasi:</strong> Diperuntukkan bagi calon murid yang berpindah domisili karena tugas orang tua/wali atau anak guru.</li></ul><h3>Persyaratan Umum</h3><ul><li>Berusia 7 tahun (prioritas utama), atau paling rendah 6 tahun pada tanggal 1 Juli tahun berjalan.</li><li>Fotokopi Akta Kelahiran / Surat Keterangan Lahir.</li><li>Fotokopi Kartu Keluarga (KK) yang diterbitkan sesuai ketentuan domisili.</li><li><strong>Tanpa Tes Calistung:</strong> Seleksi masuk SD tidak mensyaratkan tes membaca, menulis, maupun berhitung.</li></ul><h3>Alur Pendaftaran</h3><ol><li>Orang tua/wali menyiapkan berkas persyaratan dasar.</li><li>Mengunjungi ruang layanan SPMB di SDN 2 Baderan atau menghubungi WhatsApp layanan resmi.</li><li>Verifikasi berkas oleh panitia sekolah dan pencatatan pendaftaran.</li><li>Pengumuman hasil seleksi serta daftar ulang sesuai jadwal resmi dinas.</li></ol>',
    'SPMB SD Negeri 2 Baderan',
    'Informasi resmi Sistem Penerimaan Murid Baru (SPMB) SD Negeri 2 Baderan: jalur domisili, afirmasi, mutasi, syarat, dan alur pendaftaran.',
    'published'
) ON CONFLICT (slug) DO NOTHING;

INSERT INTO programs (id, title, category, summary, schedule_info, sort_order) VALUES
    ('01940000-0000-7000-8000-000000000301', 'Pembiasaan Literasi 15 Menit', 'Budaya Sekolah', 'Membaca buku non-pelajaran bersama sebelum jam pertama untuk menumbuhkan minat baca dan kosakata siswa.', 'Senin - Kamis, 07.00 WIB', 1),
    ('01940000-0000-7000-8000-000000000302', 'Jumat Bersih & Sehat', 'Karakter', 'Senam pagi bersama dilanjutkan kerja bakti menjaga kebersihan kelas dan taman sekolah.', 'Jumat, 07.00 WIB', 2),
    ('01940000-0000-7000-8000-000000000303', 'Klinik Numerasi & Sains Dasar', 'Unggulan', 'Pendampingan belajar menyenangkan berbasis praktik dan permainan edukatif bagi siswa kelas IV-VI.', 'Rabu & Sabtu', 3)
ON CONFLICT (id) DO NOTHING;

INSERT INTO extracurriculars (id, name, coach_name, schedule_text, description) VALUES
    ('01940000-0000-7000-8000-000000000401', 'Pramuka Siaga & Penggalang', 'Pembina Pramuka Sekolah', 'Jumat, 14.00 - 15.30 WIB', 'Membentuk kemandirian, kepemimpinan, keterampilan tali-temali, dan cinta alam.'),
    ('01940000-0000-7000-8000-000000000402', 'Seni Tari & Rebana', 'Guru Seni Budaya', 'Sabtu, 13.00 - 14.30 WIB', 'Pelestarian seni daerah dan pembinaan tampil percaya diri di panggung.'),
    ('01940000-0000-7000-8000-000000000403', 'Olahraga & Atletik Dasar', 'Guru PJOK', 'Rabu, 15.00 - 16.30 WIB', 'Pembinaan kebugaran jasmani, bola voli mini, dan persiapan O2SN.')
ON CONFLICT (id) DO NOTHING;

INSERT INTO facilities (id, name, category, description, condition_label, sort_order) VALUES
    ('01940000-0000-7000-8000-000000000501', 'Ruang Kelas Nyaman (6 Rombel)', 'Ruang Belajar', 'Ruang kelas terang dengan sirkulasi udara baik dan pojok baca di tiap kelas.', 'Baik', 1),
    ('01940000-0000-7000-8000-000000000502', 'Perpustakaan Sekolah', 'Literasi', 'Koleksi buku cerita anak, ensiklopedia, dan ruang baca ramah anak.', 'Baik', 2),
    ('01940000-0000-7000-8000-000000000503', 'Lapangan Upacara & Olahraga', 'Sarana Olahraga', 'Area terbuka multifungsi untuk upacara, senam pagi, dan kegiatan ekstrakurikuler.', 'Baik', 3),
    ('01940000-0000-7000-8000-000000000504', 'Musholla & Taman Sekolah', 'Penunjang', 'Sarana pembiasaan ibadah bersama dan taman hijau edukatif.', 'Baik', 4)
ON CONFLICT (id) DO NOTHING;

INSERT INTO site_settings (key, value) VALUES
    ('site_meta_title', 'SD Negeri 2 Baderan — Portal Resmi Sekolah'),
    ('site_meta_description', 'Website resmi SD Negeri 2 Baderan: profil sekolah, berita kegiatan, SPMB, prestasi, galeri, dan layanan digital terpadu.'),
    ('simba_url', 'https://surat.sdn2baderan.my.id'),
    ('simba_label', 'SIMBA (Layanan Persuratan Digital)'),
    ('tryout_url', 'https://tkasitubondo.my.id'),
    ('tryout_label', 'Portal Tryout & Evaluasi'),
    ('social_youtube', 'https://youtube.com'),
    ('social_instagram', 'https://instagram.com'),
    ('last_backup_at', 'Belum dijadwalkan')
ON CONFLICT (key) DO NOTHING;
