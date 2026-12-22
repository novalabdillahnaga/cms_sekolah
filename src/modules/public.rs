use std::path::Path as FsPath;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Form,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    errors::AppError,
    middleware::{client_ip_hash, resolve_public_base_url},
    models::*,
    modules::{load_profile_cached, load_site_meta_req},
    state::AppState,
    templates::*,
};

#[derive(Deserialize)]
pub struct NewsFilter {
    pub kategori: Option<String>,
    pub hal: Option<i64>,
}

#[derive(Deserialize)]
pub struct AchievementFilter {
    pub kategori: Option<String>,
}

#[derive(Deserialize)]
pub struct ContactForm {
    pub sender_name: String,
    pub sender_contact: Option<String>,
    pub subject: Option<String>,
    pub message: String,
    pub privacy_consent: Option<String>,
    pub website_hp: Option<String>,
}

#[derive(Deserialize)]
pub struct NewsDetailQuery {
    pub komentar: Option<String>,
}

#[derive(Deserialize)]
pub struct NewsCommentForm {
    pub author_name: String,
    pub author_role: Option<String>,
    pub comment_text: String,
    pub website_hp: Option<String>,
}

pub async fn home(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;

    let latest_news_fut = sqlx::query_as::<_, NewsItem>(
        r#"
        SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id,
               c.name AS category_name, n.cover_url, n.og_image_url, n.seo_title, n.seo_description,
               n.status, n.is_featured, n.published_at, n.author_name, n.created_at
        FROM news n
        LEFT JOIN news_categories c ON c.id = n.category_id
        WHERE n.status = 'published'
        ORDER BY n.is_featured DESC, n.published_at DESC NULLS LAST
        LIMIT 3
        "#,
    )
    .fetch_all(&state.db);

    let announcements_fut = sqlx::query_as::<_, Announcement>(
        r#"
        SELECT id, title, slug, content_html, priority, is_pinned, status,
               published_at, expires_at, created_at
        FROM announcements
        WHERE status = 'published' AND (expires_at IS NULL OR expires_at > NOW())
        ORDER BY is_pinned DESC, published_at DESC NULLS LAST
        LIMIT 4
        "#,
    )
    .fetch_all(&state.db);

    let upcoming_events_fut = sqlx::query_as::<_, EventItem>(
        r#"
        SELECT id, title, description, location, category, start_at, end_at, status
        FROM events
        WHERE status = 'published' AND end_at >= NOW()
        ORDER BY start_at ASC
        LIMIT 4
        "#,
    )
    .fetch_all(&state.db);

    let achievements_fut = sqlx::query_as::<_, Achievement>(
        r#"
        SELECT id, title, recipient_label, category, competition_name, level, year,
               result_rank, photo_url, og_image_url, consent_status, consent_reference, status
        FROM achievements
        WHERE status = 'published'
        ORDER BY year DESC, created_at DESC
        LIMIT 3
        "#,
    )
    .fetch_all(&state.db);

    let programs_fut = sqlx::query_as::<_, Program>(
        "SELECT id, title, category, summary, schedule_info, sort_order FROM programs WHERE is_published = TRUE ORDER BY sort_order ASC LIMIT 4"
    )
    .fetch_all(&state.db);

    let teachers_fut = sqlx::query_as::<_, Teacher>(
        "SELECT id, full_name, position, subject_or_duty, bio_short, photo_url, sort_order, is_published FROM teachers WHERE is_published = TRUE ORDER BY sort_order ASC, full_name ASC LIMIT 4"
    )
    .fetch_all(&state.db);

    let (latest_news, announcements, upcoming_events, achievements, programs, teachers) =
        tokio::try_join!(
            latest_news_fut,
            announcements_fut,
            upcoming_events_fut,
            achievements_fut,
            programs_fut,
            teachers_fut
        )?;

    Ok(HtmlTemplate(HomeTemplate {
        active_nav: "home",
        page_title: site.site_meta_title.clone(),
        meta_description: site.site_meta_description.clone(),
        profile,
        site,
        latest_news,
        announcements,
        upcoming_events,
        achievements,
        programs,
        galleries: vec![],
        student_works: vec![],
        teachers,
    }))
}

pub async fn profile_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;

    let teachers_fut = sqlx::query_as::<_, Teacher>(
        "SELECT id, full_name, position, subject_or_duty, bio_short, photo_url, sort_order, is_published FROM teachers WHERE is_published = TRUE ORDER BY sort_order ASC, full_name ASC LIMIT 100"
    )
    .fetch_all(&state.db);

    let facilities_fut = sqlx::query_as::<_, Facility>(
        "SELECT id, name, category, description, condition_label, photo_url, sort_order FROM facilities WHERE is_published = TRUE ORDER BY sort_order ASC LIMIT 100"
    )
    .fetch_all(&state.db);

    let (teachers, facilities) = tokio::try_join!(teachers_fut, facilities_fut)?;

    Ok(HtmlTemplate(ProfileTemplate {
        active_nav: "profil",
        page_title: format!("Profil Sekolah | {}", profile.school_name),
        meta_description: format!("Sejarah, visi misi, guru, dan fasilitas {}.", profile.school_name),
        profile,
        site,
        teachers,
        facilities,
    }))
}

pub async fn academic_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;

    let programs_fut = sqlx::query_as::<_, Program>(
        "SELECT id, title, category, summary, schedule_info, sort_order FROM programs WHERE is_published = TRUE ORDER BY sort_order ASC LIMIT 50"
    )
    .fetch_all(&state.db);

    let extracurriculars_fut = sqlx::query_as::<_, Extracurricular>(
        "SELECT id, name, coach_name, schedule_text, description, photo_url FROM extracurriculars WHERE is_published = TRUE ORDER BY name ASC LIMIT 50"
    )
    .fetch_all(&state.db);

    let calendars_fut = sqlx::query_as::<_, AcademicCalendar>(
        "SELECT id, academic_year, semester, title, start_date, end_date, notes FROM academic_calendars WHERE is_published = TRUE ORDER BY start_date ASC LIMIT 100"
    )
    .fetch_all(&state.db);

    let (programs, extracurriculars, calendars) =
        tokio::try_join!(programs_fut, extracurriculars_fut, calendars_fut)?;

    Ok(HtmlTemplate(AcademicTemplate {
        active_nav: "akademik",
        page_title: format!("Akademik & Program | {}", profile.school_name),
        meta_description: "Kurikulum, program pembiasaan, ekstrakurikuler, dan kalender pendidikan.".into(),
        profile,
        site,
        programs,
        extracurriculars,
        calendars,
    }))
}

pub async fn spmb_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;
    let page: PageItem = sqlx::query_as(
        "SELECT id, slug, title, subtitle, content_html, meta_title, meta_description, status, updated_at FROM pages WHERE slug = 'spmb' AND status = 'published'"
    )
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(HtmlTemplate(SpmbTemplate {
        active_nav: "spmb",
        page_title: if page.meta_title.is_empty() {
            format!("{} | {}", page.title, profile.school_name)
        } else {
            page.meta_title.clone()
        },
        meta_description: page.meta_description.clone(),
        profile,
        site,
        page,
    }))
}

pub async fn news_list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filter): Query<NewsFilter>,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;

    let selected = filter.kategori.unwrap_or_default();
    let per_page: i64 = 9;
    let page = filter.hal.unwrap_or(1).max(1);
    let offset = (page - 1) * per_page;

    let categories_fut =
        sqlx::query_as::<_, NewsCategory>("SELECT id, name, slug FROM news_categories ORDER BY name ASC LIMIT 50")
            .fetch_all(&state.db);

    let (categories, total_count, items): (Vec<NewsCategory>, i64, Vec<NewsItem>) = if selected.is_empty() {
        let cnt_fut = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM news WHERE status = 'published'")
            .fetch_one(&state.db);
        let rows_fut = sqlx::query_as::<_, NewsItem>(
            r#"
            SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id,
                   c.name AS category_name, n.cover_url, n.og_image_url, n.seo_title, n.seo_description,
                   n.status, n.is_featured, n.published_at, n.author_name, n.created_at
            FROM news n
            LEFT JOIN news_categories c ON c.id = n.category_id
            WHERE n.status = 'published'
            ORDER BY n.published_at DESC NULLS LAST
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(per_page)
        .bind(offset)
        .fetch_all(&state.db);

        let (cats, (cnt,), rows) = tokio::try_join!(categories_fut, cnt_fut, rows_fut)?;
        (cats, cnt, rows)
    } else {
        let cnt_fut = sqlx::query_as::<_, (i64,)>(
            "SELECT COUNT(*) FROM news n JOIN news_categories c ON c.id = n.category_id WHERE n.status = 'published' AND c.slug = $1"
        )
        .bind(&selected)
        .fetch_one(&state.db);
        let rows_fut = sqlx::query_as::<_, NewsItem>(
            r#"
            SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id,
                   c.name AS category_name, n.cover_url, n.og_image_url, n.seo_title, n.seo_description,
                   n.status, n.is_featured, n.published_at, n.author_name, n.created_at
            FROM news n
            JOIN news_categories c ON c.id = n.category_id
            WHERE n.status = 'published' AND c.slug = $1
            ORDER BY n.published_at DESC NULLS LAST
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(&selected)
        .bind(per_page)
        .bind(offset)
        .fetch_all(&state.db);

        let (cats, (cnt,), rows) = tokio::try_join!(categories_fut, cnt_fut, rows_fut)?;
        (cats, cnt, rows)
    };

    let total_pages = ((total_count + per_page - 1) / per_page).max(1);

    Ok(HtmlTemplate(NewsListTemplate {
        active_nav: "berita",
        page_title: format!("Berita & Kegiatan | {}", profile.school_name),
        meta_description: "Kabar kegiatan terbaru dan artikel pendidikan sekolah.".into(),
        profile,
        site,
        items,
        categories,
        selected_category: selected,
        page,
        total_pages,
    }))
}

pub async fn news_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<NewsDetailQuery>,
) -> Result<Response, AppError> {
    let found: Option<NewsItem> = sqlx::query_as(
        r#"
        SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id,
               c.name AS category_name, n.cover_url, n.og_image_url, n.seo_title, n.seo_description,
               n.status, n.is_featured, n.published_at, n.author_name, n.created_at
        FROM news n
        LEFT JOIN news_categories c ON c.id = n.category_id
        WHERE n.slug = $1 AND n.status = 'published'
        "#,
    )
    .bind(&slug)
    .fetch_optional(&state.db)
    .await?;

    let item = match found {
        Some(n) => n,
        None => {
            let redir: Option<(String,)> = sqlx::query_as(
                "SELECT target_slug FROM slug_redirects WHERE entity_type = 'news' AND old_slug = $1"
            )
            .bind(&slug)
            .fetch_optional(&state.db)
            .await?;
            if let Some((target,)) = redir {
                return Ok(Redirect::permanent(&format!("/berita/{target}")).into_response());
            }
            return Err(AppError::NotFound);
        }
    };

    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;

    let recent_fut = sqlx::query_as::<_, NewsItem>(
        r#"
        SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id,
               c.name AS category_name, n.cover_url, n.og_image_url, n.seo_title, n.seo_description,
               n.status, n.is_featured, n.published_at, n.author_name, n.created_at
        FROM news n
        LEFT JOIN news_categories c ON c.id = n.category_id
        WHERE n.status = 'published' AND n.id <> $1
        ORDER BY n.published_at DESC NULLS LAST
        LIMIT 5
        "#,
    )
    .bind(item.id)
    .fetch_all(&state.db);

    let comments_fut = sqlx::query_as::<_, NewsComment>(
        "SELECT id, news_id, author_name, author_role, comment_text, created_at FROM news_comments WHERE news_id = $1 AND moderation_status = 'approved' ORDER BY created_at DESC LIMIT 50"
    )
    .bind(item.id)
    .fetch_all(&state.db);

    let (recent, comments) = tokio::try_join!(recent_fut, comments_fut)?;

    let page_title = if item.seo_title.is_empty() {
        format!("{} | {}", item.title, profile.school_name)
    } else {
        item.seo_title.clone()
    };
    let meta_description = if item.seo_description.is_empty() {
        item.excerpt.clone()
    } else {
        item.seo_description.clone()
    };

    let (flash_success, flash_error) = match q.komentar.as_deref() {
        Some("ok") => (Some("Terima kasih! Komentar Anda telah diterima dan menunggu moderasi admin sekolah.".to_string()), None),
        Some("invalid") => (None, Some("Nama minimal 2 karakter dan komentar minimal 5 karakter.".to_string())),
        Some("limit") => (None, Some("Terlalu banyak pengiriman komentar dalam waktu singkat. Coba lagi nanti.".to_string())),
        _ => (None, None),
    };

    Ok(HtmlTemplate(NewsDetailTemplate {
        active_nav: "berita",
        page_title,
        meta_description,
        profile,
        site,
        item,
        recent,
        comments,
        flash_success,
        flash_error,
    })
    .into_response())
}

pub async fn submit_news_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Form(form): Form<NewsCommentForm>,
) -> Result<Response, AppError> {
    if !form.website_hp.as_deref().unwrap_or("").trim().is_empty() {
        return Ok(Redirect::to(&format!("/berita/{slug}?komentar=ok#komentar")).into_response());
    }

    let news_id: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM news WHERE slug = $1 AND status = 'published'")
            .bind(&slug)
            .fetch_optional(&state.db)
            .await?;
    let Some((nid,)) = news_id else {
        return Err(AppError::NotFound);
    };

    let ip_h = client_ip_hash(&headers);
    if !state.check_rate_limit(&format!("comment:{ip_h}"), 5, 600) {
        return Ok(Redirect::to(&format!("/berita/{slug}?komentar=limit#komentar")).into_response());
    }

    let name = form.author_name.trim();
    let text = form.comment_text.trim();
    if name.len() < 2 || text.len() < 5 || text.len() > 1500 {
        return Ok(Redirect::to(&format!("/berita/{slug}?komentar=invalid#komentar")).into_response());
    }
    let role = form
        .author_role
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Pembaca");

    sqlx::query(
        "INSERT INTO news_comments (id, news_id, author_name, author_role, comment_text, moderation_status, ip_hash) VALUES ($1, $2, $3, $4, $5, 'pending', $6)"
    )
    .bind(Uuid::now_v7())
    .bind(nid)
    .bind(name)
    .bind(role)
    .bind(text)
    .bind(&ip_h)
    .execute(&state.db)
    .await?;

    Ok(Redirect::to(&format!("/berita/{slug}?komentar=ok#komentar")).into_response())
}

pub async fn announcements_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;

    let active_fut = sqlx::query_as::<_, Announcement>(
        "SELECT id, title, slug, content_html, priority, is_pinned, status, published_at, expires_at, created_at FROM announcements WHERE status = 'published' AND (expires_at IS NULL OR expires_at > NOW()) ORDER BY is_pinned DESC, published_at DESC NULLS LAST LIMIT 50"
    )
    .fetch_all(&state.db);

    let archived_fut = sqlx::query_as::<_, Announcement>(
        "SELECT id, title, slug, content_html, priority, is_pinned, status, published_at, expires_at, created_at FROM announcements WHERE status = 'published' AND expires_at <= NOW() ORDER BY published_at DESC NULLS LAST LIMIT 15"
    )
    .fetch_all(&state.db);

    let (active_items, archived_items) = tokio::try_join!(active_fut, archived_fut)?;

    Ok(HtmlTemplate(AnnouncementsTemplate {
        active_nav: "pengumuman",
        page_title: format!("Pengumuman Resmi | {}", profile.school_name),
        meta_description: "Pengumuman resmi aktif dan arsip informasi untuk orang tua siswa.".into(),
        profile,
        site,
        active_items,
        archived_items,
    }))
}

pub async fn events_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;

    let upcoming_fut = sqlx::query_as::<_, EventItem>(
        "SELECT id, title, description, location, category, start_at, end_at, status FROM events WHERE status = 'published' AND end_at >= NOW() ORDER BY start_at ASC LIMIT 20"
    )
    .fetch_all(&state.db);

    let past_fut = sqlx::query_as::<_, EventItem>(
        "SELECT id, title, description, location, category, start_at, end_at, status FROM events WHERE status = 'published' AND end_at < NOW() ORDER BY start_at DESC LIMIT 15"
    )
    .fetch_all(&state.db);

    let (upcoming, past) = tokio::try_join!(upcoming_fut, past_fut)?;

    Ok(HtmlTemplate(EventsTemplate {
        active_nav: "agenda",
        page_title: format!("Agenda Kegiatan | {}", profile.school_name),
        meta_description: "Jadwal kegiatan sekolah terbaru zona waktu WIB.".into(),
        profile,
        site,
        upcoming,
        past,
    }))
}

pub async fn achievements_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filter): Query<AchievementFilter>,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;
    let selected = filter.kategori.unwrap_or_default();
    let items: Vec<Achievement> = if selected.is_empty() {
        sqlx::query_as(
            "SELECT id, title, recipient_label, category, competition_name, level, year, result_rank, photo_url, og_image_url, consent_status, consent_reference, status FROM achievements WHERE status = 'published' ORDER BY year DESC, created_at DESC LIMIT 100"
        )
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, title, recipient_label, category, competition_name, level, year, result_rank, photo_url, og_image_url, consent_status, consent_reference, status FROM achievements WHERE status = 'published' AND category = $1 ORDER BY year DESC, created_at DESC LIMIT 100"
        )
        .bind(&selected)
        .fetch_all(&state.db)
        .await?
    };

    Ok(HtmlTemplate(AchievementsTemplate {
        active_nav: "prestasi",
        page_title: format!("Prestasi Sekolah | {}", profile.school_name),
        meta_description: "Rekam jejak prestasi peserta didik, guru, dan sekolah.".into(),
        profile,
        site,
        items,
        selected_category: selected,
    }))
}

pub async fn galleries_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;
    let items: Vec<Gallery> = sqlx::query_as(
        "SELECT id, title, slug, category, description, cover_url, og_image_url, video_embed_url, status, published_at FROM galleries WHERE status = 'published' ORDER BY published_at DESC LIMIT 60"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(GalleriesTemplate {
        active_nav: "galeri",
        page_title: format!("Galeri Dokumentasi | {}", profile.school_name),
        meta_description: "Album foto dan dokumentasi kegiatan sekolah.".into(),
        profile,
        site,
        items,
    }))
}

pub async fn gallery_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;
    let gallery: Gallery = sqlx::query_as(
        "SELECT id, title, slug, category, description, cover_url, og_image_url, video_embed_url, status, published_at FROM galleries WHERE slug = $1 AND status = 'published'"
    )
    .bind(&slug)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound)?;

    let images: Vec<GalleryImage> = sqlx::query_as(
        "SELECT id, gallery_id, image_url, thumb_url, caption, alt_text, consent_status, consent_reference, is_published FROM gallery_images WHERE gallery_id = $1 AND is_published = TRUE ORDER BY sort_order ASC, created_at ASC LIMIT 120"
    )
    .bind(gallery.id)
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(GalleryDetailTemplate {
        active_nav: "galeri",
        page_title: format!("{} | Galeri {}", gallery.title, profile.school_name),
        meta_description: gallery.description.clone(),
        profile,
        site,
        gallery,
        images,
    }))
}

pub async fn student_works_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;
    let items: Vec<StudentWork> = sqlx::query_as(
        "SELECT id, title, category, student_attribution, class_label, description, media_url, og_image_url, consent_status, consent_reference, status FROM student_works WHERE status = 'published' AND consent_status = 'verified' ORDER BY created_at DESC LIMIT 100"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(StudentWorksTemplate {
        active_nav: "karya",
        page_title: format!("Karya Siswa | {}", profile.school_name),
        meta_description: "Kumpulan literasi, karya kreatif, dan proyek pembelajaran siswa.".into(),
        profile,
        site,
        items,
    }))
}

pub async fn documents_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;
    let items: Vec<DocumentItem> = sqlx::query_as(
        "SELECT id, title, category, description, doc_year, file_ext, file_size_bytes, storage_rel_path, download_count, status FROM documents WHERE status = 'published' ORDER BY doc_year DESC, created_at DESC LIMIT 100"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(DocumentsTemplate {
        active_nav: "unduhan",
        page_title: format!("Pusat Unduhan | {}", profile.school_name),
        meta_description: "Unduh dokumen resmi sekolah, formulir SPMB, dan kalender pendidikan.".into(),
        profile,
        site,
        items,
    }))
}

pub async fn services_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;

    let docs_fut =
        sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM documents WHERE status = 'published'")
            .fetch_one(&state.db);
    let services_fut = sqlx::query_as::<_, SchoolService>(
        "SELECT id, title, category, description, url, button_label, badge_tone, is_external, sort_order, is_published FROM school_services WHERE is_published = TRUE ORDER BY sort_order ASC, created_at ASC LIMIT 50"
    )
    .fetch_all(&state.db);

    let ((docs_count,), services) = tokio::try_join!(docs_fut, services_fut)?;

    Ok(HtmlTemplate(ServicesTemplate {
        active_nav: "layanan",
        page_title: format!("Layanan Digital Sekolah | {}", profile.school_name),
        meta_description: format!("Layanan digital dan informasi resmi {}.", profile.school_name),
        profile,
        site,
        docs_count,
        services,
    }))
}

pub async fn download_document(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    let doc: DocumentItem = sqlx::query_as(
        "SELECT id, title, category, description, doc_year, file_ext, file_size_bytes, storage_rel_path, download_count, status FROM documents WHERE id = $1 AND status = 'published'"
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound)?;

    if doc.storage_rel_path.contains("..") || doc.storage_rel_path.starts_with('/') {
        return Err(AppError::NotFound);
    }

    let _ = sqlx::query("UPDATE documents SET download_count = download_count + 1 WHERE id = $1")
        .bind(doc.id)
        .execute(&state.db)
        .await;

    let safe_name = format!("{}.{}", crate::security::slugify(&doc.title), doc.file_ext);
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!(r#"attachment; filename="{safe_name}""#))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=300"),
    );

    if state.config.download_use_x_accel {
        headers.insert(
            header::HeaderName::from_static("x-accel-redirect"),
            HeaderValue::from_str(&format!("/protected/{}", doc.storage_rel_path))
                .map_err(|_| AppError::Internal("Path dokumen tidak valid".into()))?,
        );
        return Ok((StatusCode::OK, headers).into_response());
    }

    let full_path = FsPath::new(&state.config.upload_protected_dir).join(&doc.storage_rel_path);
    let bytes = tokio::fs::read(&full_path)
        .await
        .map_err(|_| AppError::NotFound)?;
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/pdf"),
    );
    Ok((StatusCode::OK, headers, bytes).into_response())
}

pub async fn contact_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    render_contact(&state, &headers, None, None).await
}

pub async fn submit_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ContactForm>,
) -> Result<impl IntoResponse, AppError> {
    if !form.website_hp.as_deref().unwrap_or("").trim().is_empty() {
        return render_contact(
            &state,
            &headers,
            Some("Terima kasih, pesan Anda telah diterima.".into()),
            None,
        )
        .await;
    }

    let ip_h = client_ip_hash(&headers);
    if !state.check_rate_limit(&format!("contact:{ip_h}"), 5, 600) {
        return render_contact(
            &state,
            &headers,
            None,
            Some("Terlalu banyak pengiriman pesan dalam waktu singkat. Coba beberapa menit lagi.".into()),
        )
        .await;
    }

    if form.sender_name.trim().len() < 2 || form.message.trim().len() < 10 {
        return render_contact(
            &state,
            &headers,
            None,
            Some("Nama minimal 2 karakter dan isi pesan minimal 10 karakter.".into()),
        )
        .await;
    }
    if form.privacy_consent.is_none() {
        return render_contact(
            &state,
            &headers,
            None,
            Some("Mohon centang persetujuan privasi sebelum mengirim pesan.".into()),
        )
        .await;
    }

    sqlx::query(
        "INSERT INTO contact_messages (id, sender_name, sender_contact, subject, message, privacy_consent, moderation_status, ip_hash) VALUES ($1, $2, $3, $4, $5, TRUE, 'pending', $6)"
    )
    .bind(Uuid::now_v7())
    .bind(form.sender_name.trim())
    .bind(form.sender_contact.unwrap_or_default().trim())
    .bind(form.subject.unwrap_or_else(|| "Pertanyaan Umum".into()).trim())
    .bind(form.message.trim())
    .bind(&ip_h)
    .execute(&state.db)
    .await?;

    render_contact(
        &state,
        &headers,
        Some("Pesan Anda berhasil dikirim dan menunggu moderasi admin sekolah.".into()),
        None,
    )
    .await
}

async fn render_contact(
    state: &AppState,
    headers: &HeaderMap,
    flash_success: Option<String>,
    flash_error: Option<String>,
) -> Result<HtmlTemplate<ContactTemplate>, AppError> {
    let profile = load_profile_cached(state).await?;
    let site = load_site_meta_req(state, headers).await;
    let approved_messages: Vec<ContactMessage> = sqlx::query_as(
        "SELECT id, sender_name, sender_contact, subject, message, moderation_status, admin_reply, created_at FROM contact_messages WHERE moderation_status = 'approved' ORDER BY created_at DESC LIMIT 12"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(ContactTemplate {
        active_nav: "kontak",
        page_title: format!("Hubungi Kami & Buku Tamu | {}", profile.school_name),
        meta_description: "Alamat, peta lokasi, kontak resmi, dan buku tamu termoderasi.".into(),
        profile,
        site,
        approved_messages,
        flash_success,
        flash_error,
    }))
}

pub async fn search_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<SearchQuery>,
) -> Result<impl IntoResponse, AppError> {
    let profile = load_profile_cached(&state).await?;
    let site = load_site_meta_req(&state, &headers).await;
    let term = q.q.unwrap_or_default().trim().to_string();

    let results: Vec<SearchResultRow> = if term.len() >= 2 {
        sqlx::query_as(
            r#"
            WITH q AS (SELECT plainto_tsquery('simple', $1) AS query)
            SELECT 'Berita' AS kind, title, COALESCE(excerpt, '') AS snippet, '/berita/' || slug AS url
            FROM news, q WHERE status = 'published' AND search_vector @@ q.query
            UNION ALL
            SELECT 'Pengumuman' AS kind, title, COALESCE(left(regexp_replace(content_html, '<[^>]+>', ' ', 'g'), 160), '') AS snippet, '/pengumuman' AS url
            FROM announcements, q WHERE status = 'published' AND search_vector @@ q.query
            UNION ALL
            SELECT 'Agenda' AS kind, title, COALESCE(left(description, 160), '') AS snippet, '/agenda' AS url
            FROM events, q WHERE status = 'published' AND search_vector @@ q.query
            UNION ALL
            SELECT 'Unduhan' AS kind, title, COALESCE(left(description, 160), '') AS snippet, '/unduhan' AS url
            FROM documents, q WHERE status = 'published' AND search_vector @@ q.query
            LIMIT 30
            "#,
        )
        .bind(&term)
        .fetch_all(&state.db)
        .await?
    } else {
        vec![]
    };

    Ok(HtmlTemplate(SearchTemplate {
        active_nav: "cari",
        page_title: format!("Pencarian: {} | {}", term, profile.school_name),
        meta_description: "Pencarian informasi berita, pengumuman, agenda, dan dokumen sekolah.".into(),
        profile,
        site,
        query: term,
        results,
    }))
}

pub async fn robots_txt(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /api\nSitemap: {}/sitemap.xml\n",
        resolve_public_base_url(&state.config.base_url, &headers)
    );
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], body)
}

pub async fn sitemap_xml(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    let base = resolve_public_base_url(&state.config.base_url, &headers);
    let news_slugs: Vec<(String,)> =
        sqlx::query_as("SELECT slug FROM news WHERE status = 'published' ORDER BY published_at DESC LIMIT 200")
            .fetch_all(&state.db)
            .await
            .unwrap_or_default();

    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#);
    for path in [
        "", "/profil", "/akademik", "/spmb", "/berita", "/pengumuman",
        "/agenda", "/prestasi", "/galeri", "/karya-siswa", "/unduhan", "/layanan", "/kontak",
    ] {
        xml.push_str(&format!("<url><loc>{base}{path}</loc></url>"));
    }
    for (slug,) in news_slugs {
        xml.push_str(&format!("<url><loc>{base}/berita/{slug}</loc></url>"));
    }
    xml.push_str("</urlset>");
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], xml)
}

pub async fn rss_xml(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    let base = resolve_public_base_url(&state.config.base_url, &headers);
    let items: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT title, slug, excerpt FROM news WHERE status = 'published' ORDER BY published_at DESC NULLS LAST LIMIT 20"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let site = load_site_meta_req(&state, &headers).await;
    let mut xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>{brand} — {school}</title><link>{base}</link><description>Kabar dan publikasi resmi {school}</description>"#,
        brand = site.brand_name,
        school = site.school_name,
        base = base
    );
    for (title, slug, excerpt) in items {
        xml.push_str(&format!(
            "<item><title><![CDATA[{title}]]></title><link>{base}/berita/{slug}</link><description><![CDATA[{excerpt}]]></description></item>"
        ));
    }
    xml.push_str("</channel></rss>");
    ([(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")], xml)
}

pub async fn health_live() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

pub async fn health_ready(State(state): State<AppState>) -> impl IntoResponse {
    match sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(&state.db).await {
        Ok(_) => (StatusCode::OK, "READY"),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "DB_UNAVAILABLE"),
    }
}
