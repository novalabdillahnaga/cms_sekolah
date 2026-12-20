-- ============================================================================
-- MIGRATION 0002: Penyempurnaan v1.2 — Seed Data Lengkap & Aset Vektor Awal
-- Aman dijalankan pada database existing (semua INSERT bersifat idempotent)
-- ============================================================================

-- Lengkapi gambar default vektor pada profil sekolah bila masih kosong
UPDATE school_profile
SET
    hero_image_url = CASE WHEN hero_image_url = '' THEN '/static/img/vectors/hero-school.svg' ELSE hero_image_url END,
    principal_photo_url = CASE WHEN principal_photo_url = '' THEN '/static/img/vectors/principal-avatar.svg' ELSE principal_photo_url END,
    org_structure_url = CASE WHEN org_structure_url = '' THEN '/static/img/vectors/facility-school.svg' ELSE org_structure_url END
WHERE id = 1;

-- Lengkapi foto vektor default pada fasilitas & ekskul yang belum punya foto
UPDATE facilities
SET photo_url = '/static/img/vectors/facility-school.svg'
WHERE photo_url = '';

UPDATE extracurriculars
SET photo_url = '/static/img/vectors/gallery-kids.svg'
WHERE photo_url = '';

-- Seed GTK (Guru & Tendik) contoh bila tabel masih kosong
INSERT INTO teachers (id, full_name, position, subject_or_duty, bio_short, photo_url, sort_order, is_published) VALUES
    ('01940000-0000-7000-8000-000000000601', 'Kepala SD Negeri 2 Baderan, S.Pd.', 'Kepala Sekolah', 'Manajemen & Supervisi Pendidikan', 'Memimpin pengembangan mutu pembelajaran, budaya literasi, dan pelayanan digital sekolah.', '/static/img/vectors/principal-avatar.svg', 1, TRUE),
    ('01940000-0000-7000-8000-000000000602', 'Siti Rahmawati, S.Pd.SD.', 'Guru Kelas Tinggi', 'Wali Kelas VI & Koordinator Literasi', 'Membina kesiapan literasi-numerasi siswa kelas akhir serta program sudut baca kelas.', '/static/img/vectors/teacher-female.svg', 2, TRUE),
    ('01940000-0000-7000-8000-000000000603', 'Ahmad Fauzi, S.Pd.', 'Guru PJOK', 'Pendidikan Jasmani & Pembina Olahraga', 'Mengelola pembiasaan senam pagi, pembinaan atletik dasar, dan ekstrakurikuler olahraga.', '/static/img/vectors/teacher-male.svg', 3, TRUE),
    ('01940000-0000-7000-8000-000000000604', 'Nurul Hidayah, S.Pd.I.', 'Guru PAI', 'Pendidikan Agama & Pembinaan Karakter', 'Membimbing pembiasaan ibadah, akhlak mulia, dan kegiatan keagamaan sekolah.', '/static/img/vectors/teacher-female.svg', 4, TRUE)
ON CONFLICT (id) DO NOTHING;

-- Seed Berita contoh agar beranda & halaman berita langsung hidup
INSERT INTO news (id, title, slug, excerpt, content_html, category_id, cover_url, status, is_featured, published_at, author_name) VALUES
(
    '01940000-0000-7000-8000-000000000701',
    'Pembiasaan Literasi Pagi 15 Menit Tingkatkan Minat Baca Peserta Didik',
    'pembiasaan-literasi-pagi-15-menit',
    'Setiap pagi sebelum jam pelajaran pertama, peserta didik membaca buku cerita pilihan di pojok baca kelas untuk menumbuhkan budaya literasi.',
    '<p>SD Negeri 2 Baderan secara konsisten menjalankan program <strong>Literasi Pagi 15 Menit</strong> setiap hari Senin hingga Kamis. Peserta didik bebas memilih buku cerita bergambar, ensiklopedia sains dasar, maupun cerita rakyat Nusantara yang tersedia di pojok baca masing-masing kelas.</p><p>Setelah membaca, perwakilan siswa menceritakan kembali intisari bacaan secara lisan di depan teman sekelas. Kegiatan ini melatih keberanian berbicara, memperkaya kosakata, serta membangun kecintaan belajar sejak dini.</p>',
    '01940000-0000-7000-8000-000000000103',
    '/static/img/vectors/news-activity.svg',
    'published',
    TRUE,
    NOW() - INTERVAL '3 days',
    'Tim Redaksi Sekolah'
),
(
    '01940000-0000-7000-8000-000000000702',
    'Siswa SDN 2 Baderan Raih Juara pada Ajang Lomba Mata Pelajaran Tingkat Kecamatan',
    'juara-lomba-mapel-tingkat-kecamatan',
    'Berkat pendampingan rutin Klinik Numerasi dan dukungan orang tua, tim perwakilan sekolah berhasil membawa pulang piala pada kompetisi tingkat kecamatan.',
    '<p>Kabar membanggakan datang dari ajang kompetisi akademik tingkat kecamatan. Perwakilan peserta didik SD Negeri 2 Baderan berhasil meraih peringkat terbaik pada cabang Matematika dan Literasi.</p><p>Capaian ini merupakan buah dari latihan rutin melalui program <em>Klinik Numerasi &amp; Sains Dasar</em> serta sinergi pembinaan yang hangat antara guru dan wali murid.</p>',
    '01940000-0000-7000-8000-000000000102',
    '/static/img/vectors/achievement-trophy.svg',
    'published',
    TRUE,
    NOW() - INTERVAL '8 days',
    'Tim Redaksi Sekolah'
),
(
    '01940000-0000-7000-8000-000000000703',
    'Jumat Bersih dan Sehat: Kolaborasi Guru dan Siswa Merawat Taman Edukatif',
    'jumat-bersih-sehat-merawat-taman',
    'Kegiatan senam pagi ceria dilanjutkan kerja bakti penataan taman toga dan kebersihan lingkungan kelas agar belajar semakin nyaman.',
    '<p>Suasana ceria tampak sejak pukul 07.00 WIB saat seluruh warga sekolah mengikuti senam pagi bersama di lapangan upacara. Usai senam, tiap rombongan belajar bergotong royong merapikan taman kelas dan memilah sampah organik serta anorganik.</p><p>Pembiasaan ini menanamkan rasa tanggung jawab bersama dalam menjaga sekolah yang bersih, hijau, dan ramah anak.</p>',
    '01940000-0000-7000-8000-000000000101',
    '/static/img/vectors/facility-school.svg',
    'published',
    FALSE,
    NOW() - INTERVAL '14 days',
    'Tim Redaksi Sekolah'
)
ON CONFLICT (id) DO NOTHING;

-- Seed Pengumuman contoh
INSERT INTO announcements (id, title, slug, content_html, priority, is_pinned, status, published_at, expires_at) VALUES
(
    '01940000-0000-7000-8000-000000000801',
    'Informasi Awal Persiapan SPMB Tahun Ajaran 2026/2027 (Tanpa Tes Calistung)',
    'info-persiapan-spmb-2026',
    '<p>Diberitahukan kepada masyarakat dan calon wali murid bahwa informasi jalur Domisili, Afirmasi, dan Mutasi mengacu pada Permendikdasmen Nomor 3 Tahun 2025. Silakan membaca panduan lengkap pada menu <strong>SPMB</strong>.</p>',
    'penting',
    TRUE,
    'published',
    NOW() - INTERVAL '2 days',
    NOW() + INTERVAL '90 days'
),
(
    '01940000-0000-7000-8000-000000000802',
    'Jadwal Pengambilan Rapor dan Pertemuan Orang Tua/Wali Murid',
    'jadwal-pengambilan-rapor',
    '<p>Orang tua/wali murid dimohon hadir sesuai jadwal kelas masing-masing untuk menerima laporan perkembangan belajar peserta didik dan berdiskusi bersama wali kelas.</p>',
    'normal',
    FALSE,
    'published',
    NOW() - INTERVAL '5 days',
    NOW() + INTERVAL '45 days'
)
ON CONFLICT (id) DO NOTHING;

-- Seed Agenda contoh
INSERT INTO events (id, title, description, location, category, start_at, end_at, status) VALUES
(
    '01940000-0000-7000-8000-000000000901',
    'Upacara Bendera & Apresiasi Siswa Berprestasi',
    'Pelaksanaan upacara bendera hari Senin dilanjutkan penyerahan piagam penghargaan bagi siswa teladan literasi bulanan.',
    'Lapangan Upacara SDN 2 Baderan',
    'Kegiatan Sekolah',
    NOW() + INTERVAL '4 days',
    NOW() + INTERVAL '4 days' + INTERVAL '2 hours',
    'published'
),
(
    '01940000-0000-7000-8000-000000000902',
    'Pertemuan Komite & Sosialisasi Program Semester',
    'Koordinasi bersama komite sekolah dan perwakilan wali murid terkait agenda pembelajaran dan kegiatan ekstrakurikuler.',
    'Ruang Pertemuan SDN 2 Baderan',
    'Rapat & Komite',
    NOW() + INTERVAL '11 days',
    NOW() + INTERVAL '11 days' + INTERVAL '3 hours',
    'published'
),
(
    '01940000-0000-7000-8000-000000000903',
    'Gelar Karya Proyek Profil Pelajar & Pentas Seni',
    'Pameran karya kreatif peserta didik kelas I hingga VI disertai pentas seni tari dan baca puisi.',
    'Halaman SDN 2 Baderan',
    'Kesiswaan',
    NOW() + INTERVAL '25 days',
    NOW() + INTERVAL '25 days' + INTERVAL '5 hours',
    'published'
)
ON CONFLICT (id) DO NOTHING;

-- Seed Prestasi contoh (berstatus verified sesuai UU PDP Pasal 25)
INSERT INTO achievements (id, title, recipient_label, category, competition_name, level, year, result_rank, photo_url, consent_status, consent_reference, status) VALUES
(
    '01940000-0000-7000-8000-000000001001',
    'Juara 1 Olimpiade Sains & Numerasi Dasar',
    'Tim Sains Kelas V SDN 2 Baderan',
    'Peserta Didik',
    'OSN Tingkat Kecamatan Sumbermalang',
    'Kecamatan',
    2026,
    'Juara 1',
    '/static/img/vectors/achievement-trophy.svg',
    'verified',
    'Izin Publikasi Wali #2026-01',
    'published'
),
(
    '01940000-0000-7000-8000-000000001002',
    'Juara 2 Festival Lomba Seni Siswa (FLS2N) Tari Tradisional',
    'Sanggar Tari SDN 2 Baderan',
    'Peserta Didik',
    'FLS2N Jenjang SD Kabupaten Situbondo',
    'Kabupaten',
    2026,
    'Juara 2',
    '/static/img/vectors/achievement-trophy.svg',
    'verified',
    'Izin Publikasi Wali #2026-02',
    'published'
),
(
    '01940000-0000-7000-8000-000000001003',
    'Sekolah Ramah Literasi & Tata Kelola Digital',
    'SD Negeri 2 Baderan',
    'Sekolah',
    'Apresiasi Inovasi Layanan Pendidikan Dasar',
    'Kabupaten',
    2025,
    'Terbaik',
    '/static/img/vectors/facility-school.svg',
    'not_required',
    '',
    'published'
)
ON CONFLICT (id) DO NOTHING;

-- Seed Galeri & Foto contoh (menggunakan vektor awal yang siap diganti foto asli)
INSERT INTO galleries (id, title, slug, category, description, cover_url, status, published_at) VALUES
(
    '01940000-0000-7000-8000-000000001101',
    'Aktivitas Belajar Aktif & Pojok Literasi',
    'aktivitas-belajar-aktif-pojok-literasi',
    'Pembelajaran',
    'Dokumentasi suasana pembelajaran kolaboratif di ruang kelas dan perpustakaan sekolah.',
    '/static/img/vectors/news-activity.svg',
    'published',
    NOW() - INTERVAL '6 days'
),
(
    '01940000-0000-7000-8000-000000001102',
    'Kegiatan Ekstrakurikuler Pramuka & Seni',
    'kegiatan-ekstrakurikuler-pramuka-seni',
    'Ekstrakurikuler',
    'Momen kebersamaan latihan pramuka, seni tari, dan olahraga ceria setiap akhir pekan.',
    '/static/img/vectors/gallery-kids.svg',
    'published',
    NOW() - INTERVAL '12 days'
)
ON CONFLICT (id) DO NOTHING;

INSERT INTO gallery_images (id, gallery_id, image_url, thumb_url, caption, alt_text, sort_order, consent_status, is_published) VALUES
    ('01940000-0000-7000-8000-000000001111', '01940000-0000-7000-8000-000000001101', '/static/img/vectors/news-activity.svg', '/static/img/vectors/news-activity.svg', 'Ilustrasi suasana pembelajaran interaktif di kelas', 'Pembelajaran interaktif SDN 2 Baderan', 1, 'not_required', TRUE),
    ('01940000-0000-7000-8000-000000001112', '01940000-0000-7000-8000-000000001101', '/static/img/vectors/facility-school.svg', '/static/img/vectors/facility-school.svg', 'Ilustrasi lingkungan sekolah yang bersih dan asri', 'Lingkungan sekolah SDN 2 Baderan', 2, 'not_required', TRUE),
    ('01940000-0000-7000-8000-000000001113', '01940000-0000-7000-8000-000000001102', '/static/img/vectors/gallery-kids.svg', '/static/img/vectors/gallery-kids.svg', 'Ilustrasi dokumentasi ekstrakurikuler ceria', 'Ekstrakurikuler SDN 2 Baderan', 1, 'not_required', TRUE)
ON CONFLICT (id) DO NOTHING;

-- Seed Karya Siswa contoh (berstatus verified sesuai UU PDP Pasal 25)
INSERT INTO student_works (id, title, category, student_attribution, class_label, description, media_url, consent_status, consent_reference, status) VALUES
(
    '01940000-0000-7000-8000-000000001201',
    'Puisi: Pagi Cerah di Lereng Desa Baderan',
    'Literasi',
    'Aisyah N.',
    'Kelas V',
    'Karya puisi bertema keindahan alam desa dan semangat berangkat sekolah bersama teman.',
    '/static/img/vectors/student-work.svg',
    'verified',
    'Izin Publikasi Wali #KS-01',
    'published'
),
(
    '01940000-0000-7000-8000-000000001202',
    'Poster Edukasi: Pilah Sampah, Bumi Bahagia',
    'Karya Kreatif',
    'Kelompok Hijau',
    'Kelas IV',
    'Poster gambar tangan yang mengajak warga sekolah menjaga kebersihan taman dan memilah sampah.',
    '/static/img/vectors/student-work.svg',
    'verified',
    'Izin Publikasi Wali #KS-02',
    'published'
),
(
    '01940000-0000-7000-8000-000000001203',
    'Miniatur Siklus Air Sederhana dari Bahan Daur Ulang',
    'Proyek Sains',
    'Tim Sains Cilik',
    'Kelas VI',
    'Media pembelajaran buatan siswa untuk menjelaskan proses penguapan dan hujan secara visual.',
    '/static/img/vectors/news-activity.svg',
    'verified',
    'Izin Publikasi Wali #KS-03',
    'published'
)
ON CONFLICT (id) DO NOTHING;

-- Seed Kalender Pendidikan contoh
INSERT INTO academic_calendars (id, academic_year, semester, title, start_date, end_date, notes, is_published) VALUES
    ('01940000-0000-7000-8000-000000001301', '2026/2027', 'Ganjil', 'Masa Pengenalan Lingkungan Sekolah (MPLS)', '2026-07-13', '2026-07-15', 'Pengenalan lingkungan sekolah ramah anak bagi murid baru', TRUE),
    ('01940000-0000-7000-8000-000000001302', '2026/2027', 'Ganjil', 'Asesmen Tengah Semester (ATS)', '2026-09-21', '2026-09-26', 'Evaluasi capaian pembelajaran tengah semester', TRUE),
    ('01940000-0000-7000-8000-000000001303', '2026/2027', 'Ganjil', 'Asesmen Sumatif Akhir Semester (ASAS)', '2026-12-07', '2026-12-12', 'Penilaian akhir semester ganjil', TRUE),
    ('01940000-0000-7000-8000-000000001304', '2026/2027', 'Genap', 'Penerimaan Murid Baru (SPMB)', '2027-06-14', '2027-06-26', 'Mengacu Permendikdasmen No. 3 Tahun 2025', TRUE)
ON CONFLICT (id) DO NOTHING;
