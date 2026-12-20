use axum::{
    extract::{Multipart, Path, State},
    response::{IntoResponse, Redirect, Response},
    Form,
};
use axum_extra::extract::CookieJar;
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use serde::Deserialize;
use tokio::fs;
use uuid::Uuid;

use crate::{
    db::write_audit,
    errors::AppError,
    middleware::{require_auth, verify_csrf},
    models::*,
    modules::{load_profile, load_site_meta},
    security::{hash_password, is_valid_pdf, sanitize_html, slugify},
    state::AppState,
    templates::*,
};

fn redirect_login() -> Response {
    Redirect::to("/admin/login").into_response()
}

pub async fn dashboard(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let site = load_site_meta(&state).await;

    let (news_published,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM news WHERE status = 'published'")
            .fetch_one(&state.db)
            .await?;
    let (news_draft,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM news WHERE status IN ('draft', 'review')")
            .fetch_one(&state.db)
            .await?;
    let (pending_messages,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM contact_messages WHERE moderation_status = 'pending'")
            .fetch_one(&state.db)
            .await?;
    let (total_downloads,): (i64,) =
        sqlx::query_as("SELECT COALESCE(SUM(download_count), 0)::BIGINT FROM documents")
            .fetch_one(&state.db)
            .await?;

    let recent_audits: Vec<AuditLogRow> = sqlx::query_as(
        "SELECT id, actor_label, action, entity_type, summary, created_at FROM audit_logs ORDER BY created_at DESC LIMIT 8"
    )
    .fetch_all(&state.db)
    .await?;

    let upcoming_events: Vec<EventItem> = sqlx::query_as(
        "SELECT id, title, description, location, category, start_at, end_at, status FROM events WHERE end_at >= NOW() ORDER BY start_at ASC LIMIT 5"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminDashboardTemplate {
        active_menu: "dashboard",
        page_title: "Dashboard",
        user,
        news_published,
        news_draft,
        pending_messages,
        total_downloads,
        last_backup_at: site.last_backup_at,
        recent_audits,
        upcoming_events,
    })
    .into_response())
}

// ======================= BERITA CMS =======================
pub async fn news_list(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<NewsItem> = sqlx::query_as(
        r#"
        SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id,
               c.name AS category_name, n.cover_url, n.seo_title, n.seo_description,
               n.status, n.is_featured, n.published_at, n.author_name, n.created_at
        FROM news n
        LEFT JOIN news_categories c ON c.id = n.category_id
        ORDER BY n.created_at DESC
        LIMIT 50
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminNewsListTemplate {
        active_menu: "berita",
        page_title: "Kelola Berita",
        user,
        items,
        flash: None,
    })
    .into_response())
}

pub async fn news_new_form(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let categories: Vec<NewsCategory> =
        sqlx::query_as("SELECT id, name, slug FROM news_categories ORDER BY name ASC")
            .fetch_all(&state.db)
            .await?;

    Ok(HtmlTemplate(AdminNewsFormTemplate {
        active_menu: "berita",
        page_title: "Tulis Berita Baru",
        user,
        categories,
        item: None,
        error: None,
    })
    .into_response())
}

pub async fn news_edit_form(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let categories: Vec<NewsCategory> =
        sqlx::query_as("SELECT id, name, slug FROM news_categories ORDER BY name ASC")
            .fetch_all(&state.db)
            .await?;
    let item: NewsItem = sqlx::query_as(
        r#"
        SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id,
               c.name AS category_name, n.cover_url, n.seo_title, n.seo_description,
               n.status, n.is_featured, n.published_at, n.author_name, n.created_at
        FROM news n LEFT JOIN news_categories c ON c.id = n.category_id WHERE n.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(HtmlTemplate(AdminNewsFormTemplate {
        active_menu: "berita",
        page_title: "Sunting Berita",
        user,
        categories,
        item: Some(item),
        error: None,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct NewsFormPayload {
    pub csrf_token: String,
    pub id: Option<String>,
    pub title: String,
    pub slug: Option<String>,
    pub category_id: Option<String>,
    pub excerpt: String,
    pub content_html: String,
    pub cover_url: Option<String>,
    pub status: String,
    pub is_featured: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
}

pub async fn news_save(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<NewsFormPayload>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    let title = form.title.trim();
    if title.len() < 4 {
        return Err(AppError::Validation("Judul berita minimal 4 karakter.".into()));
    }
    let clean_html = sanitize_html(&form.content_html);
    let slug = match form.slug.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => slugify(s),
        None => slugify(title),
    };
    let cat_id = form
        .category_id
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| Uuid::parse_str(s).ok());
    let is_featured = form.is_featured.is_some();
    let status = match form.status.as_str() {
        "draft" | "review" | "published" | "archived" => form.status.as_str(),
        _ => "draft",
    };
    let pub_at: Option<DateTime<Utc>> = if status == "published" {
        Some(Utc::now())
    } else {
        None
    };

    if let Some(existing_id) = form
        .id
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| Uuid::parse_str(s).ok())
    {
        // Simpan revisi sebelumnya & cek redirect slug bila berubah setelah terbit
        let prev: Option<(String, String, String, String, String)> = sqlx::query_as(
            "SELECT title, slug, excerpt, content_html, status FROM news WHERE id = $1"
        )
        .bind(existing_id)
        .fetch_optional(&state.db)
        .await?;

        if let Some((old_title, old_slug, old_excerpt, old_content, old_status)) = prev {
            let _ = sqlx::query(
                "INSERT INTO news_revisions (id, news_id, title, excerpt, content_html, edited_by) VALUES ($1, $2, $3, $4, $5, $6)"
            )
            .bind(Uuid::now_v7())
            .bind(existing_id)
            .bind(&old_title)
            .bind(&old_excerpt)
            .bind(&old_content)
            .bind(user.id)
            .execute(&state.db)
            .await;

            if old_status == "published" && old_slug != slug {
                let _ = sqlx::query(
                    "INSERT INTO slug_redirects (id, entity_type, old_slug, target_slug) VALUES ($1, 'news', $2, $3) ON CONFLICT (entity_type, old_slug) DO UPDATE SET target_slug = EXCLUDED.target_slug"
                )
                .bind(Uuid::now_v7())
                .bind(&old_slug)
                .bind(&slug)
                .execute(&state.db)
                .await;
            }
        }

        sqlx::query(
            r#"
            UPDATE news SET
                title = $1, slug = $2, excerpt = $3, content_html = $4,
                category_id = $5, cover_url = $6, seo_title = $7, seo_description = $8,
                status = $9, is_featured = $10,
                published_at = COALESCE(published_at, $11),
                updated_by = $12, updated_at = NOW()
            WHERE id = $13
            "#,
        )
        .bind(title)
        .bind(&slug)
        .bind(form.excerpt.trim())
        .bind(&clean_html)
        .bind(cat_id)
        .bind(form.cover_url.unwrap_or_default().trim())
        .bind(form.seo_title.unwrap_or_default().trim())
        .bind(form.seo_description.unwrap_or_default().trim())
        .bind(status)
        .bind(is_featured)
        .bind(pub_at)
        .bind(user.id)
        .bind(existing_id)
        .execute(&state.db)
        .await?;

        write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "news", &existing_id.to_string(), title).await;
    } else {
        let new_id = Uuid::now_v7();
        sqlx::query(
            r#"
            INSERT INTO news (id, title, slug, excerpt, content_html, category_id, cover_url, seo_title, seo_description, status, is_featured, published_at, author_name, created_by)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            "#,
        )
        .bind(new_id)
        .bind(title)
        .bind(&slug)
        .bind(form.excerpt.trim())
        .bind(&clean_html)
        .bind(cat_id)
        .bind(form.cover_url.unwrap_or_default().trim())
        .bind(form.seo_title.unwrap_or_default().trim())
        .bind(form.seo_description.unwrap_or_default().trim())
        .bind(status)
        .bind(is_featured)
        .bind(pub_at)
        .bind(&user.full_name)
        .bind(user.id)
        .execute(&state.db)
        .await?;

        write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "news", &new_id.to_string(), title).await;
    }

    Ok(Redirect::to("/admin/berita").into_response())
}

// ======================= PENGUMUMAN =======================
pub async fn announcements_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<Announcement> = sqlx::query_as(
        "SELECT id, title, slug, content_html, priority, is_pinned, status, published_at, expires_at, created_at FROM announcements ORDER BY created_at DESC LIMIT 30"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminAnnouncementsTemplate {
        active_menu: "pengumuman",
        page_title: "Kelola Pengumuman",
        user,
        items,
        flash: None,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct AnnouncementForm {
    pub csrf_token: String,
    pub title: String,
    pub priority: String,
    pub content_html: String,
    pub is_pinned: Option<String>,
    pub expires_at: Option<String>,
}

pub async fn announcements_create(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<AnnouncementForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    let exp: Option<DateTime<Utc>> = form
        .expires_at
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").ok())
        .map(|ndt| {
            let wib = chrono::FixedOffset::east_opt(7 * 3600).unwrap();
            wib.from_local_datetime(&ndt).single().map(|d| d.with_timezone(&Utc))
        })
        .flatten();

    let id = Uuid::now_v7();
    let slug = format!("{}-{}", slugify(&form.title), &id.to_string()[..6]);
    sqlx::query(
        "INSERT INTO announcements (id, title, slug, content_html, priority, is_pinned, status, published_at, expires_at, created_by) VALUES ($1, $2, $3, $4, $5, $6, 'published', NOW(), $7, $8)"
    )
    .bind(id)
    .bind(form.title.trim())
    .bind(&slug)
    .bind(sanitize_html(&form.content_html))
    .bind(match form.priority.as_str() { "penting" | "mendesak" => form.priority.as_str(), _ => "normal" })
    .bind(form.is_pinned.is_some())
    .bind(exp)
    .bind(user.id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "announcement", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/pengumuman").into_response())
}

// ======================= AGENDA =======================
pub async fn events_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<EventItem> = sqlx::query_as(
        "SELECT id, title, description, location, category, start_at, end_at, status FROM events ORDER BY start_at DESC LIMIT 30"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminEventsTemplate {
        active_menu: "agenda",
        page_title: "Kelola Agenda",
        user,
        items,
        flash: None,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct EventForm {
    pub csrf_token: String,
    pub title: String,
    pub category: String,
    pub location: String,
    pub start_at: String,
    pub end_at: String,
    pub description: String,
}

pub async fn events_create(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<EventForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    let wib = chrono::FixedOffset::east_opt(7 * 3600).unwrap();
    let parse_wib = |s: &str| -> Result<DateTime<Utc>, AppError> {
        let ndt = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M")
            .map_err(|_| AppError::Validation("Format tanggal/waktu agenda tidak valid.".into()))?;
        wib.from_local_datetime(&ndt)
            .single()
            .map(|d| d.with_timezone(&Utc))
            .ok_or_else(|| AppError::Validation("Waktu lokal WIB tidak valid.".into()))
    };
    let start_at = parse_wib(&form.start_at)?;
    let end_at = parse_wib(&form.end_at)?;
    if start_at >= end_at {
        return Err(AppError::Validation("Waktu mulai harus lebih awal dari waktu selesai.".into()));
    }

    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO events (id, title, description, location, category, start_at, end_at, status, created_by) VALUES ($1, $2, $3, $4, $5, $6, $7, 'published', $8)"
    )
    .bind(id)
    .bind(form.title.trim())
    .bind(form.description.trim())
    .bind(form.location.trim())
    .bind(form.category.trim())
    .bind(start_at)
    .bind(end_at)
    .bind(user.id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "event", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/agenda").into_response())
}

// ======================= SPMB PAGE =======================
pub async fn spmb_form(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let page: PageItem = sqlx::query_as(
        "SELECT id, slug, title, subtitle, content_html, meta_title, meta_description, status, updated_at FROM pages WHERE slug = 'spmb'"
    )
    .fetch_one(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminSpmbTemplate {
        active_menu: "spmb",
        page_title: "Kelola Halaman SPMB",
        user,
        page,
        flash: None,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct SpmbUpdateForm {
    pub csrf_token: String,
    pub title: String,
    pub subtitle: String,
    pub content_html: String,
}

pub async fn spmb_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<SpmbUpdateForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    sqlx::query(
        "UPDATE pages SET title = $1, subtitle = $2, content_html = $3, updated_by = $4, updated_at = NOW() WHERE slug = 'spmb'"
    )
    .bind(form.title.trim())
    .bind(form.subtitle.trim())
    .bind(sanitize_html(&form.content_html))
    .bind(user.id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "page", "spmb", "Memperbarui panduan SPMB").await;
    Ok(Redirect::to("/admin/spmb").into_response())
}

// ======================= PROFIL SEKOLAH & GTK =======================
pub async fn profile_form(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let profile = load_profile(&state.db).await?;
    let teachers: Vec<Teacher> = sqlx::query_as(
        "SELECT id, full_name, position, subject_or_duty, bio_short, photo_url, sort_order, is_published FROM teachers ORDER BY sort_order ASC, full_name ASC"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminProfileTemplate {
        active_menu: "profil",
        page_title: "Profil Sekolah & GTK",
        user,
        profile,
        teachers,
        flash: None,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct ProfileUpdateForm {
    pub csrf_token: String,
    pub school_name: String,
    pub npsn: String,
    pub accreditation: String,
    pub tagline: String,
    pub hero_title: String,
    pub hero_subtitle: String,
    pub principal_name: String,
    pub principal_message: String,
    pub vision: String,
    pub mission_html: String,
    pub students_count: i32,
    pub teachers_count: i32,
    pub classes_count: i32,
    pub address: String,
    pub whatsapp: String,
    pub email: String,
}

pub async fn profile_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<ProfileUpdateForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    sqlx::query(
        r#"
        UPDATE school_profile SET
            school_name = $1, npsn = $2, accreditation = $3, tagline = $4,
            hero_title = $5, hero_subtitle = $6, principal_name = $7, principal_message = $8,
            vision = $9, mission_html = $10, students_count = $11, teachers_count = $12,
            classes_count = $13, address = $14, whatsapp = $15, email = $16, updated_at = NOW()
        WHERE id = 1
        "#,
    )
    .bind(form.school_name.trim())
    .bind(form.npsn.trim())
    .bind(form.accreditation.trim())
    .bind(form.tagline.trim())
    .bind(form.hero_title.trim())
    .bind(form.hero_subtitle.trim())
    .bind(form.principal_name.trim())
    .bind(form.principal_message.trim())
    .bind(form.vision.trim())
    .bind(sanitize_html(&form.mission_html))
    .bind(form.students_count)
    .bind(form.teachers_count)
    .bind(form.classes_count)
    .bind(form.address.trim())
    .bind(form.whatsapp.trim())
    .bind(form.email.trim())
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "school_profile", "1", "Memperbarui profil sekolah").await;
    Ok(Redirect::to("/admin/profil").into_response())
}

// ======================= PRESTASI (GERBANG PRIVASI UU PDP PASAL 25) =======================
pub async fn achievements_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<Achievement> = sqlx::query_as(
        "SELECT id, title, recipient_label, category, competition_name, level, year, result_rank, photo_url, consent_status, consent_reference, status FROM achievements ORDER BY year DESC, created_at DESC"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminAchievementsTemplate {
        active_menu: "prestasi",
        page_title: "Prestasi & Privasi Anak",
        user,
        items,
        flash: None,
        error: None,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct AchievementForm {
    pub csrf_token: String,
    pub title: String,
    pub recipient_label: String,
    pub category: String,
    pub competition_name: String,
    pub level: String,
    pub year: i32,
    pub result_rank: String,
    pub consent_status: String,
    pub consent_reference: Option<String>,
    pub status: String,
}

pub async fn achievements_create(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<AchievementForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    // Penegakan UU PDP Pasal 25 di level aplikasi (selain CHECK constraint DB)
    if form.category == "Peserta Didik" && form.status == "published" && form.consent_status != "verified" {
        return Err(AppError::Validation(
            "Ditolak (UU PDP Pasal 25): Prestasi Peserta Didik tidak dapat diterbitkan sebelum izin orang tua/wali berstatus Terverifikasi.".into(),
        ));
    }

    let id = Uuid::now_v7();
    sqlx::query(
        r#"
        INSERT INTO achievements (id, title, recipient_label, category, competition_name, level, year, result_rank, consent_status, consent_reference, status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(id)
    .bind(form.title.trim())
    .bind(form.recipient_label.trim())
    .bind(form.category.trim())
    .bind(form.competition_name.trim())
    .bind(form.level.trim())
    .bind(form.year)
    .bind(form.result_rank.trim())
    .bind(form.consent_status.trim())
    .bind(form.consent_reference.unwrap_or_default().trim())
    .bind(form.status.trim())
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "achievement", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/prestasi").into_response())
}

// ======================= PUSAT UNDUHAN (PROTECTED STORAGE) =======================
pub async fn documents_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<DocumentItem> = sqlx::query_as(
        "SELECT id, title, category, description, doc_year, file_ext, file_size_bytes, storage_rel_path, download_count, status FROM documents ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminDocumentsTemplate {
        active_menu: "unduhan",
        page_title: "Pusat Unduhan",
        user,
        items,
        flash: None,
    })
    .into_response())
}

pub async fn documents_upload(
    State(state): State<AppState>,
    jar: CookieJar,
    mut multipart: Multipart,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    let mut csrf = String::new();
    let mut title = String::new();
    let mut category = String::from("Umum");
    let mut description = String::new();
    let mut doc_year: i32 = 2026;
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::Validation("Payload unggahan tidak valid.".into()))?
    {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "csrf_token" => csrf = field.text().await.unwrap_or_default(),
            "title" => title = field.text().await.unwrap_or_default(),
            "category" => category = field.text().await.unwrap_or_else(|_| "Umum".into()),
            "description" => description = field.text().await.unwrap_or_default(),
            "doc_year" => doc_year = field.text().await.ok().and_then(|v| v.parse().ok()).unwrap_or(2026),
            "file" => {
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|_| AppError::Validation("Gagal membaca file dokumen.".into()))?;
                if bytes.len() > state.config.max_upload_doc_bytes {
                    return Err(AppError::Validation("Ukuran dokumen melebihi batas maksimal.".into()));
                }
                file_bytes = Some(bytes.to_vec());
            }
            _ => {}
        }
    }

    verify_csrf(&user, &csrf)?;
    let bytes = file_bytes.ok_or_else(|| AppError::Validation("File PDF wajib dipilih.".into()))?;
    if !is_valid_pdf(&bytes) {
        return Err(AppError::Validation("Hanya file PDF valid yang diizinkan di Pusat Unduhan.".into()));
    }

    let id = Uuid::now_v7();
    let rel_path = format!("documents/{id}.pdf");
    let full_dir = format!("{}/documents", state.config.upload_protected_dir);
    fs::create_dir_all(&full_dir)
        .await
        .map_err(|e| AppError::Internal(format!("Gagal membuat folder dokumen: {e}")))?;
    fs::write(format!("{}/{rel_path}", state.config.upload_protected_dir), &bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Gagal menyimpan file: {e}")))?;

    sqlx::query(
        "INSERT INTO documents (id, title, category, description, doc_year, file_ext, file_size_bytes, storage_rel_path, status) VALUES ($1, $2, $3, $4, $5, 'pdf', $6, $7, 'published')"
    )
    .bind(id)
    .bind(title.trim())
    .bind(category.trim())
    .bind(description.trim())
    .bind(doc_year)
    .bind(bytes.len() as i64)
    .bind(&rel_path)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPLOAD", "document", &id.to_string(), title.trim()).await;
    Ok(Redirect::to("/admin/unduhan").into_response())
}

// ======================= MODERASI PESAN KONTAK =======================
pub async fn messages_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<ContactMessage> = sqlx::query_as(
        "SELECT id, sender_name, sender_contact, subject, message, moderation_status, admin_reply, created_at FROM contact_messages ORDER BY created_at DESC LIMIT 50"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminMessagesTemplate {
        active_menu: "pesan",
        page_title: "Moderasi Pesan & Buku Tamu",
        user,
        items,
        flash: None,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct ModerateMessageForm {
    pub csrf_token: String,
    pub moderation_status: String,
    pub admin_reply: Option<String>,
}

pub async fn message_moderate(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<ModerateMessageForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    let status = match form.moderation_status.as_str() {
        "approved" | "spam" | "archived" => form.moderation_status.as_str(),
        _ => "pending",
    };
    let reply = form.admin_reply.unwrap_or_default();

    sqlx::query(
        "UPDATE contact_messages SET moderation_status = $1, admin_reply = $2, replied_at = CASE WHEN $2 <> '' THEN NOW() ELSE replied_at END WHERE id = $3"
    )
    .bind(status)
    .bind(reply.trim())
    .bind(id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "MODERATE", "contact_message", &id.to_string(), status).await;
    Ok(Redirect::to("/admin/pesan").into_response())
}

// ======================= PENGATURAN & PENGGUNA =======================
pub async fn settings_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    if !user.can_manage_settings() {
        return Err(AppError::Forbidden);
    }
    let site = load_site_meta(&state).await;
    let users: Vec<UserRow> = sqlx::query_as(
        "SELECT id, full_name, email, role_code, is_active, last_login_at FROM users ORDER BY created_at ASC"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(HtmlTemplate(AdminSettingsTemplate {
        active_menu: "pengaturan",
        page_title: "Pengaturan & Pengguna",
        user,
        site,
        users,
        flash: None,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct CreateUserForm {
    pub csrf_token: String,
    pub full_name: String,
    pub email: String,
    pub role_code: String,
    pub password: String,
}

pub async fn users_create(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<CreateUserForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    if !user.is_super_admin() {
        return Err(AppError::Forbidden);
    }
    if form.password.len() < 10 {
        return Err(AppError::Validation("Kata sandi pengguna minimal 10 karakter.".into()));
    }

    let hash = hash_password(form.password, &state.argon2_semaphore).await?;
    let role = match form.role_code.as_str() {
        "super_admin" | "operator" | "editor" | "kontributor" => form.role_code.as_str(),
        _ => "editor",
    };
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO users (id, full_name, email, password_hash, role_code, is_active) VALUES ($1, $2, $3, $4, $5, TRUE)"
    )
    .bind(id)
    .bind(form.full_name.trim())
    .bind(form.email.trim().to_lowercase())
    .bind(&hash)
    .bind(role)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "user", &id.to_string(), form.email.trim()).await;
    Ok(Redirect::to("/admin/pengaturan").into_response())
}
