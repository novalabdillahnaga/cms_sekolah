-- ============================================================================
-- MIGRATION 0007: Indeks Performa Tambahan (v2.7.1)
-- Mempercepat query halaman publik & menghindari sequential scan saat data tumbuh.
-- ============================================================================

CREATE INDEX IF NOT EXISTS idx_galleries_pub ON galleries(status, published_at DESC);
CREATE INDEX IF NOT EXISTS idx_gallery_images_pub ON gallery_images(gallery_id, is_published, sort_order, created_at);
CREATE INDEX IF NOT EXISTS idx_student_works_pub ON student_works(status, consent_status, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_documents_pub ON documents(status, doc_year DESC, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_programs_pub ON programs(is_published, sort_order);
CREATE INDEX IF NOT EXISTS idx_facilities_pub ON facilities(is_published, sort_order);
CREATE INDEX IF NOT EXISTS idx_academic_cal_pub ON academic_calendars(is_published, start_date);
CREATE INDEX IF NOT EXISTS idx_extracurriculars_pub ON extracurriculars(is_published, name);
