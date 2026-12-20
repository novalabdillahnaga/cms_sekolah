-- ============================================================================
-- MIGRATION 0003: Upgrade Aset Ilustrasi Vuexy Flat Design WebP (v1.3)
-- Hanya mengganti path /static/img/vectors/*.svg bawaan; foto upload /media/* aman!
-- ============================================================================

UPDATE school_profile SET
    hero_image_url = CASE WHEN hero_image_url = '' OR hero_image_url LIKE '/static/img/vectors/%' THEN '/static/img/illustrations/hero-school.webp' ELSE hero_image_url END,
    principal_photo_url = CASE WHEN principal_photo_url = '' OR principal_photo_url LIKE '/static/img/vectors/%' THEN '/static/img/illustrations/principal-avatar.webp' ELSE principal_photo_url END,
    org_structure_url = CASE WHEN org_structure_url = '' OR org_structure_url LIKE '/static/img/vectors/%' THEN '/static/img/illustrations/facility-school.webp' ELSE org_structure_url END
WHERE id = 1;

UPDATE teachers SET photo_url = '/static/img/illustrations/principal-avatar.webp'
WHERE photo_url IN ('/static/img/vectors/principal-avatar.svg', '/static/img/vectors/teacher-male.svg', '');

UPDATE teachers SET photo_url = '/static/img/illustrations/teacher-female.webp'
WHERE photo_url = '/static/img/vectors/teacher-female.svg';

UPDATE facilities SET photo_url = '/static/img/illustrations/facility-school.webp'
WHERE photo_url = '' OR photo_url LIKE '/static/img/vectors/%';

UPDATE extracurriculars SET photo_url = '/static/img/illustrations/classroom-activity.webp'
WHERE photo_url = '' OR photo_url LIKE '/static/img/vectors/%';

UPDATE news SET cover_url = '/static/img/illustrations/classroom-activity.webp'
WHERE cover_url = '/static/img/vectors/news-activity.svg';

UPDATE news SET cover_url = '/static/img/illustrations/achievement-trophy.webp'
WHERE cover_url = '/static/img/vectors/achievement-trophy.svg';

UPDATE news SET cover_url = '/static/img/illustrations/facility-school.webp'
WHERE cover_url = '/static/img/vectors/facility-school.svg';

UPDATE achievements SET photo_url = '/static/img/illustrations/achievement-trophy.webp'
WHERE photo_url = '' OR photo_url = '/static/img/vectors/achievement-trophy.svg';

UPDATE achievements SET photo_url = '/static/img/illustrations/facility-school.webp'
WHERE photo_url = '/static/img/vectors/facility-school.svg';

UPDATE galleries SET cover_url = '/static/img/illustrations/classroom-activity.webp'
WHERE cover_url = '' OR cover_url LIKE '/static/img/vectors/%';

UPDATE gallery_images SET
    image_url = CASE
        WHEN image_url = '/static/img/vectors/facility-school.svg' THEN '/static/img/illustrations/facility-school.webp'
        WHEN image_url LIKE '/static/img/vectors/%' THEN '/static/img/illustrations/classroom-activity.webp'
        ELSE image_url
    END,
    thumb_url = CASE
        WHEN thumb_url = '/static/img/vectors/facility-school.svg' THEN '/static/img/illustrations/facility-school.webp'
        WHEN thumb_url LIKE '/static/img/vectors/%' THEN '/static/img/illustrations/classroom-activity.webp'
        ELSE thumb_url
    END;

UPDATE student_works SET media_url = '/static/img/illustrations/classroom-activity.webp'
WHERE media_url = '' OR media_url LIKE '/static/img/vectors/%';
