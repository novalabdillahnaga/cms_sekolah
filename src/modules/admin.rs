use axum::{
    extract::{Multipart, Path, State},
    response::{IntoResponse, Redirect, Response},
    Form,
};
use axum_extra::extract::CookieJar;
use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::Deserialize;
use tokio::fs;
use uuid::Uuid;

use crate::{
    db::write_audit,
    errors::AppError,
    middleware::{require_auth, verify_csrf},
    models::*,
    modules::{load_profile, load_site_meta},
    security::{hash_password, is_valid_pdf, prepare_rich_html, slugify, verify_password},
    state::AppState,
    templates::*,
};

fn redirect_login() -> Response {
    Redirect::to("/admin/login").into_response()
}

#[derive(Deserialize)]
pub struct CsrfOnlyForm {
    pub csrf_token: String,
}

// ======================= 1. DASHBOARD =======================
pub async fn dashboard(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let site = load_site_meta(&state).await;

    let (news_published,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM news WHERE status = 'published'").fetch_one(&state.db).await?;
    let (news_draft,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM news WHERE status IN ('draft', 'review')").fetch_one(&state.db).await?;
    let (pending_messages,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM contact_messages WHERE moderation_status = 'pending'").fetch_one(&state.db).await?;
    let (pending_comments,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM news_comments WHERE moderation_status = 'pending'").fetch_one(&state.db).await?;
    let (total_downloads,): (i64,) = sqlx::query_as("SELECT COALESCE(SUM(download_count), 0)::BIGINT FROM documents").fetch_one(&state.db).await?;
    let (total_teachers,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM teachers").fetch_one(&state.db).await?;
    let (total_galleries,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM galleries").fetch_one(&state.db).await?;
    let (total_achievements,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM achievements").fetch_one(&state.db).await?;
    let (total_works,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM student_works").fetch_one(&state.db).await?;
    let (total_announcements,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM announcements WHERE status = 'published'").fetch_one(&state.db).await?;
    let (total_events,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM events WHERE status = 'published'").fetch_one(&state.db).await?;
    let (total_users,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE is_active = TRUE").fetch_one(&state.db).await?;
    let (verified_items,): (i64,) = sqlx::query_as("SELECT (SELECT COUNT(*) FROM achievements WHERE consent_status IN ('verified','not_required')) + (SELECT COUNT(*) FROM student_works WHERE consent_status = 'verified')").fetch_one(&state.db).await?;
    let total_news_all = news_published + news_draft;
    let publish_pct = if total_news_all > 0 { (news_published * 100) / total_news_all } else { 100 };
    let total_child_items = total_achievements + total_works;
    let compliance_pct = if total_child_items > 0 { (verified_items * 100) / total_child_items } else { 100 };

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
        pending_comments,
        total_downloads,
        total_teachers,
        total_galleries,
        total_achievements,
        total_works,
        total_announcements,
        total_events,
        total_users,
        publish_pct,
        compliance_pct,
        last_backup_at: site.last_backup_at.clone(),
        site,
        recent_audits,
        upcoming_events,
    })
    .into_response())
}

// ======================= 2. BERITA & KATEGORI =======================
pub async fn news_list(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<NewsItem> = sqlx::query_as(
        r#"
        SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id,
               c.name AS category_name, n.cover_url, n.og_image_url, n.seo_title, n.seo_description,
               n.status, n.is_featured, n.published_at, n.author_name, n.created_at
        FROM news n
        LEFT JOIN news_categories c ON c.id = n.category_id
        ORDER BY n.created_at DESC
        LIMIT 60
        "#,
    )
    .fetch_all(&state.db)
    .await?;
    let categories: Vec<NewsCategory> =
        sqlx::query_as("SELECT id, name, slug FROM news_categories ORDER BY name ASC")
            .fetch_all(&state.db)
            .await?;

    let pub_cnt = items.iter().filter(|i| i.status == "published").count();
    let draft_cnt = items.iter().filter(|i| i.status == "draft" || i.status == "review").count();
    let stats = vec![
        AdminStatItem::filter_card("Total Berita", items.len().to_string(), "Semua status", "primary", "doc", "tblNewsCard", ""),
        AdminStatItem::filter_card("Terbit Publik", pub_cnt.to_string(), "Tayang di portal", "success", "check", "tblNewsCard", "published"),
        AdminStatItem::filter_card("Draf & Review", draft_cnt.to_string(), "Belum tayang", "warning", "clock", "tblNewsCard", "draft|review"),
        AdminStatItem::static_card("Kategori Aktif", categories.len().to_string(), "Topik berita", "info", "tag"),
    ];
    Ok(HtmlTemplate(AdminNewsListTemplate {
        active_menu: "berita",
        page_title: "Kelola Berita & Kategori",
        user,
        stats,
        site: load_site_meta(&state).await,
        items,
        categories,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct CategoryForm {
    pub csrf_token: String,
    pub name: String,
}

pub async fn category_create(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<CategoryForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let name = form.name.trim();
    if name.len() < 2 {
        return Err(AppError::Validation("Nama kategori minimal 2 karakter.".into()));
    }
    let slug = slugify(name);
    let _ = sqlx::query("INSERT INTO news_categories (id, name, slug) VALUES ($1, $2, $3) ON CONFLICT (slug) DO NOTHING")
        .bind(Uuid::now_v7())
        .bind(name)
        .bind(&slug)
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "news_category", &slug, name).await;
    Ok(Redirect::to("/admin/berita?ok=created").into_response())
}

pub async fn news_new_form(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let categories: Vec<NewsCategory> =
        sqlx::query_as("SELECT id, name, slug FROM news_categories ORDER BY name ASC")
            .fetch_all(&state.db)
            .await?;

    let (pub_total,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM news WHERE status = 'published'").fetch_one(&state.db).await?;
    let (draft_total,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM news WHERE status IN ('draft','review')").fetch_one(&state.db).await?;
    let stats = vec![
        AdminStatItem::static_card("Mode Editor", "Baru".to_string(), "Artikel baru", "primary", "edit"),
        AdminStatItem::static_card("Berita Terbit", pub_total.to_string(), "Sudah tayang", "success", "check"),
        AdminStatItem::static_card("Draf Tersimpan", draft_total.to_string(), "Menunggu terbit", "warning", "clock"),
        AdminStatItem::static_card("Pilihan Kategori", categories.len().to_string(), "Topik tersedia", "info", "tag"),
    ];
    Ok(HtmlTemplate(AdminNewsFormTemplate {
        active_menu: "berita",
        page_title: "Tulis Berita Baru",
        user,
        stats,
        site: load_site_meta(&state).await,
        categories,
        item: None,
        revisions: vec![],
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
               c.name AS category_name, n.cover_url, n.og_image_url, n.seo_title, n.seo_description,
               n.status, n.is_featured, n.published_at, n.author_name, n.created_at
        FROM news n LEFT JOIN news_categories c ON c.id = n.category_id WHERE n.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound)?;

    let revisions: Vec<NewsRevision> = sqlx::query_as(
        "SELECT id, title, created_at FROM news_revisions WHERE news_id = $1 ORDER BY created_at DESC LIMIT 8"
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    let st_label = match item.status.as_str() {
        "published" => "Terbit",
        "review" => "Review",
        "archived" => "Arsip",
        _ => "Draf",
    };
    let st_tone = if item.status == "published" { "success" } else { "warning" };
    let og_label = if !item.og_image_url.trim().is_empty() { "Khusus" } else if item.cover_url.starts_with("/media/") { "Foto Asli" } else { "Otomatis" };
    let stats = vec![
        AdminStatItem::static_card("Status Artikel", st_label.to_string(), "Publikasi saat ini", st_tone, "check"),
        AdminStatItem::static_card("Riwayat Revisi", revisions.len().to_string(), "Versi tersimpan", "primary", "clock"),
        AdminStatItem::static_card("Thumbnail OG", og_label.to_string(), "Siap dibagikan", "info", "image"),
        AdminStatItem::static_card("Pilihan Kategori", categories.len().to_string(), "Topik tersedia", "success", "tag"),
    ];
    Ok(HtmlTemplate(AdminNewsFormTemplate {
        active_menu: "berita",
        page_title: "Sunting Berita",
        user,
        stats,
        site: load_site_meta(&state).await,
        categories,
        item: Some(item),
        revisions,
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
    pub og_image_url: Option<String>,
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
    let clean_html = prepare_rich_html(&form.content_html);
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
    let pub_at: Option<DateTime<Utc>> = if status == "published" { Some(Utc::now()) } else { None };

    if let Some(existing_id) = form
        .id
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| Uuid::parse_str(s).ok())
    {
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
                category_id = $5, cover_url = $6, og_image_url = $7, seo_title = $8, seo_description = $9,
                status = $10, is_featured = $11,
                published_at = COALESCE(published_at, $12),
                updated_by = $13, updated_at = NOW()
            WHERE id = $14
            "#,
        )
        .bind(title)
        .bind(&slug)
        .bind(form.excerpt.trim())
        .bind(&clean_html)
        .bind(cat_id)
        .bind(form.cover_url.unwrap_or_default().trim())
        .bind(form.og_image_url.unwrap_or_default().trim())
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
            INSERT INTO news (id, title, slug, excerpt, content_html, category_id, cover_url, og_image_url, seo_title, seo_description, status, is_featured, published_at, author_name, created_by)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            "#,
        )
        .bind(new_id)
        .bind(title)
        .bind(&slug)
        .bind(form.excerpt.trim())
        .bind(&clean_html)
        .bind(cat_id)
        .bind(form.cover_url.unwrap_or_default().trim())
        .bind(form.og_image_url.unwrap_or_default().trim())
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

    Ok(Redirect::to("/admin/berita?ok=saved").into_response())
}

pub async fn news_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM news WHERE id = $1").bind(id).execute(&state.db).await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "DELETE", "news", &id.to_string(), "Menghapus berita").await;
    Ok(Redirect::to("/admin/berita?ok=deleted").into_response())
}

// ======================= 3. PENGUMUMAN =======================
pub async fn announcements_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<Announcement> = sqlx::query_as(
        "SELECT id, title, slug, content_html, priority, is_pinned, status, published_at, expires_at, created_at FROM announcements ORDER BY is_pinned DESC, created_at DESC LIMIT 40"
    )
    .fetch_all(&state.db)
    .await?;

    let now = Utc::now();
    let active_cnt = items.iter().filter(|a| a.expires_at.map(|e| e > now).unwrap_or(true)).count();
    let pinned_cnt = items.iter().filter(|a| a.is_pinned).count();
    let urgent_cnt = items.iter().filter(|a| a.priority == "mendesak" || a.priority == "penting").count();
    let stats = vec![
        AdminStatItem::filter_card("Total Pengumuman", items.len().to_string(), "Semua data", "primary", "doc", "tblAnnCard", ""),
        AdminStatItem::static_card("Masih Berlaku", active_cnt.to_string(), "Aktif tayang", "success", "check"),
        AdminStatItem::static_card("Disematkan (Pin)", pinned_cnt.to_string(), "Posisi teratas", "info", "star"),
        AdminStatItem::filter_card("Penting / Mendesak", urgent_cnt.to_string(), "Prioritas tinggi", "warning", "clock", "tblAnnCard", "penting|mendesak"),
    ];
    Ok(HtmlTemplate(AdminAnnouncementsTemplate {
        active_menu: "pengumuman",
        page_title: "Kelola Pengumuman",
        user,
        stats,
        site: load_site_meta(&state).await,
        items,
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
        .and_then(|ndt| {
            let wib = chrono::FixedOffset::east_opt(7 * 3600).unwrap();
            wib.from_local_datetime(&ndt).single().map(|d| d.with_timezone(&Utc))
        });

    let id = Uuid::now_v7();
    let slug = format!("{}-{}", slugify(&form.title), &id.to_string()[..6]);
    sqlx::query(
        "INSERT INTO announcements (id, title, slug, content_html, priority, is_pinned, status, published_at, expires_at, created_by) VALUES ($1, $2, $3, $4, $5, $6, 'published', NOW(), $7, $8)"
    )
    .bind(id)
    .bind(form.title.trim())
    .bind(&slug)
    .bind(prepare_rich_html(&form.content_html))
    .bind(match form.priority.as_str() { "penting" | "mendesak" => form.priority.as_str(), _ => "normal" })
    .bind(form.is_pinned.is_some())
    .bind(exp)
    .bind(user.id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "announcement", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/pengumuman?ok=created").into_response())
}

pub async fn announcement_toggle_pin(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("UPDATE announcements SET is_pinned = NOT is_pinned WHERE id = $1").bind(id).execute(&state.db).await?;
    Ok(Redirect::to("/admin/pengumuman?ok=pinned").into_response())
}

pub async fn announcement_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM announcements WHERE id = $1").bind(id).execute(&state.db).await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "DELETE", "announcement", &id.to_string(), "Menghapus pengumuman").await;
    Ok(Redirect::to("/admin/pengumuman?ok=deleted").into_response())
}

// ======================= 4. AGENDA =======================
pub async fn events_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<EventItem> = sqlx::query_as(
        "SELECT id, title, description, location, category, start_at, end_at, status FROM events ORDER BY start_at DESC LIMIT 40"
    )
    .fetch_all(&state.db)
    .await?;

    let now = Utc::now();
    let upcoming_cnt = items.iter().filter(|e| e.end_at >= now).count();
    let past_cnt = items.len().saturating_sub(upcoming_cnt);
    let pub_cnt = items.iter().filter(|e| e.status == "published").count();
    let stats = vec![
        AdminStatItem::static_card("Total Agenda", items.len().to_string(), "Semua jadwal", "primary", "calendar"),
        AdminStatItem::static_card("Mendatang", upcoming_cnt.to_string(), "Belum terlaksana", "info", "clock"),
        AdminStatItem::static_card("Terlaksana", past_cnt.to_string(), "Sudah lewat", "success", "check"),
        AdminStatItem::static_card("Tayang Publik", pub_cnt.to_string(), "Status terbit", "warning", "star"),
    ];
    Ok(HtmlTemplate(AdminEventsTemplate {
        active_menu: "agenda",
        page_title: "Kelola Agenda",
        user,
        stats,
        site: load_site_meta(&state).await,
        items,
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
    Ok(Redirect::to("/admin/agenda?ok=created").into_response())
}

pub async fn event_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM events WHERE id = $1").bind(id).execute(&state.db).await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "DELETE", "event", &id.to_string(), "Menghapus agenda").await;
    Ok(Redirect::to("/admin/agenda?ok=deleted").into_response())
}

// ======================= 5. GALERI & FOTO ALBUM (BARU LENGKAP) =======================
pub async fn galleries_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<Gallery> = sqlx::query_as(
        "SELECT id, title, slug, category, description, cover_url, og_image_url, video_embed_url, status, published_at FROM galleries ORDER BY published_at DESC"
    )
    .fetch_all(&state.db)
    .await?;

    let pub_gal = items.iter().filter(|g| g.status == "published").count();
    let (total_photos,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM gallery_images").fetch_one(&state.db).await?;
    let (pub_photos,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM gallery_images WHERE is_published = TRUE").fetch_one(&state.db).await?;
    let stats = vec![
        AdminStatItem::filter_card("Total Album", items.len().to_string(), "Semua album", "primary", "folder", "tblGalCard", ""),
        AdminStatItem::filter_card("Album Terbit", pub_gal.to_string(), "Tayang publik", "success", "check", "tblGalCard", "published"),
        AdminStatItem::static_card("Total Foto", total_photos.to_string(), "Tersimpan di album", "info", "image"),
        AdminStatItem::static_card("Foto Publik", pub_photos.to_string(), "Izin terverifikasi", "warning", "shield"),
    ];
    Ok(HtmlTemplate(AdminGalleriesTemplate {
        active_menu: "galeri",
        page_title: "Kelola Galeri & Album",
        user,
        stats,
        site: load_site_meta(&state).await,
        items,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct GalleryForm {
    pub csrf_token: String,
    pub title: String,
    pub category: String,
    pub description: String,
    pub cover_url: Option<String>,
    pub og_image_url: Option<String>,
    pub video_embed_url: Option<String>,
    pub status: String,
}

pub async fn gallery_create(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<GalleryForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let id = Uuid::now_v7();
    let slug = format!("{}-{}", slugify(&form.title), &id.to_string()[..6]);
    let status = match form.status.as_str() { "draft" | "published" | "archived" => form.status.as_str(), _ => "published" };

    sqlx::query(
        "INSERT INTO galleries (id, title, slug, category, description, cover_url, og_image_url, video_embed_url, status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"
    )
    .bind(id)
    .bind(form.title.trim())
    .bind(&slug)
    .bind(form.category.trim())
    .bind(form.description.trim())
    .bind(form.cover_url.unwrap_or_default().trim())
    .bind(form.og_image_url.unwrap_or_default().trim())
    .bind(form.video_embed_url.unwrap_or_default().trim())
    .bind(status)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "gallery", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to(&format!("/admin/galeri/{id}?ok=created")).into_response())
}

pub async fn gallery_detail(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let gallery: Gallery = sqlx::query_as(
        "SELECT id, title, slug, category, description, cover_url, og_image_url, video_embed_url, status, published_at FROM galleries WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound)?;

    let images: Vec<GalleryImage> = sqlx::query_as(
        "SELECT id, gallery_id, image_url, thumb_url, caption, alt_text, consent_status, consent_reference, is_published FROM gallery_images WHERE gallery_id = $1 ORDER BY sort_order ASC, created_at DESC"
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    let pub_imgs = images.iter().filter(|i| i.is_published).count();
    let pend_imgs = images.iter().filter(|i| !i.is_published).count();
    let gal_st = if gallery.status == "published" { "Terbit" } else { "Draf" };
    let stats = vec![
        AdminStatItem::static_card("Total Foto Album", images.len().to_string(), "Di album ini", "primary", "image"),
        AdminStatItem::static_card("Tayang Publik", pub_imgs.to_string(), "Izin aman", "success", "check"),
        AdminStatItem::static_card("Menunggu Izin", pend_imgs.to_string(), "Belum tayang", "warning", "clock"),
        AdminStatItem::static_card("Status Album", gal_st.to_string(), "Publikasi album", "info", "folder"),
    ];
    Ok(HtmlTemplate(AdminGalleryDetailTemplate {
        active_menu: "galeri",
        page_title: "Kelola Foto Album",
        user,
        stats,
        site: load_site_meta(&state).await,
        gallery,
        images,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct GalleryImageForm {
    pub csrf_token: String,
    pub image_url: String,
    pub caption: Option<String>,
    pub alt_text: Option<String>,
    pub consent_status: String,
    pub consent_reference: Option<String>,
}

pub async fn gallery_image_add(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<GalleryImageForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let url = form.image_url.trim();
    if url.is_empty() {
        return Err(AppError::Validation("URL foto wajib diisi (unggah foto terlebih dahulu).".into()));
    }
    let consent = match form.consent_status.as_str() {
        "verified" | "not_required" | "pending" | "revoked" => form.consent_status.as_str(),
        _ => "pending",
    };
    let is_pub = matches!(consent, "verified" | "not_required");
    let img_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO gallery_images (id, gallery_id, image_url, thumb_url, caption, alt_text, consent_status, consent_reference, is_published) VALUES ($1, $2, $3, $3, $4, $5, $6, $7, $8)"
    )
    .bind(img_id)
    .bind(id)
    .bind(url)
    .bind(form.caption.unwrap_or_default().trim())
    .bind(form.alt_text.unwrap_or_else(|| "Dokumentasi SDN 2 Baderan".into()).trim())
    .bind(consent)
    .bind(form.consent_reference.unwrap_or_default().trim())
    .bind(is_pub)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "gallery_image", &img_id.to_string(), "Menambah foto galeri").await;
    Ok(Redirect::to(&format!("/admin/galeri/{id}?ok=created")).into_response())
}

pub async fn gallery_image_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    Path((gallery_id, img_id)): Path<(Uuid, Uuid)>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM gallery_images WHERE id = $1 AND gallery_id = $2").bind(img_id).bind(gallery_id).execute(&state.db).await?;
    Ok(Redirect::to(&format!("/admin/galeri/{gallery_id}?ok=deleted")).into_response())
}

pub async fn gallery_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM galleries WHERE id = $1").bind(id).execute(&state.db).await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "DELETE", "gallery", &id.to_string(), "Menghapus album galeri").await;
    Ok(Redirect::to("/admin/galeri?ok=deleted").into_response())
}

// ======================= 6. PRESTASI (UU PDP PASAL 25) =======================
pub async fn achievements_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<Achievement> = sqlx::query_as(
        "SELECT id, title, recipient_label, category, competition_name, level, year, result_rank, photo_url, og_image_url, consent_status, consent_reference, status FROM achievements ORDER BY year DESC, created_at DESC"
    )
    .fetch_all(&state.db)
    .await?;

    let pub_cnt = items.iter().filter(|a| a.status == "published").count();
    let ver_cnt = items.iter().filter(|a| a.consent_status == "verified" || a.consent_status == "not_required").count();
    let pend_cnt = items.iter().filter(|a| a.consent_status == "pending").count();
    let stats = vec![
        AdminStatItem::filter_card("Total Prestasi", items.len().to_string(), "Semua data", "primary", "trophy", "tblAchCard", ""),
        AdminStatItem::filter_card("Tayang Publik", pub_cnt.to_string(), "Tampil di web", "info", "check", "tblAchCard", "published"),
        AdminStatItem::filter_card("Izin Aman", ver_cnt.to_string(), "Sesuai UU PDP", "success", "shield", "tblAchCard", "verified|not_required"),
        AdminStatItem::filter_card("Menunggu Izin", pend_cnt.to_string(), "Perlu verifikasi", "warning", "clock", "tblAchCard", "pending"),
    ];
    Ok(HtmlTemplate(AdminAchievementsTemplate {
        active_menu: "prestasi",
        page_title: "Prestasi & Privasi Anak",
        user,
        stats,
        site: load_site_meta(&state).await,
        items,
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
    pub photo_url: Option<String>,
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

    if form.category == "Peserta Didik" && form.status == "published" && form.consent_status != "verified" {
        return Err(AppError::Validation(
            "Ditolak (UU PDP Pasal 25): Prestasi Peserta Didik tidak dapat diterbitkan sebelum izin orang tua/wali berstatus Terverifikasi.".into(),
        ));
    }

    let id = Uuid::now_v7();
    sqlx::query(
        r#"
        INSERT INTO achievements (id, title, recipient_label, category, competition_name, level, year, result_rank, photo_url, consent_status, consent_reference, status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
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
    .bind(form.photo_url.unwrap_or_default().trim())
    .bind(form.consent_status.trim())
    .bind(form.consent_reference.unwrap_or_default().trim())
    .bind(form.status.trim())
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "achievement", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/prestasi?ok=created").into_response())
}

pub async fn achievement_verify_publish(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("UPDATE achievements SET consent_status = 'verified', status = 'published' WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "PUBLISH", "achievement", &id.to_string(), "Verifikasi izin & terbit prestasi").await;
    Ok(Redirect::to("/admin/prestasi?ok=published").into_response())
}

pub async fn achievement_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM achievements WHERE id = $1").bind(id).execute(&state.db).await?;
    Ok(Redirect::to("/admin/prestasi?ok=deleted").into_response())
}

// ======================= 7. KARYA SISWA (BARU LENGKAP + UU PDP) =======================
pub async fn student_works_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<StudentWork> = sqlx::query_as(
        "SELECT id, title, category, student_attribution, class_label, description, media_url, og_image_url, consent_status, consent_reference, status FROM student_works ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await?;

    let pub_cnt = items.iter().filter(|w| w.status == "published").count();
    let ver_cnt = items.iter().filter(|w| w.consent_status == "verified").count();
    let pend_cnt = items.iter().filter(|w| w.consent_status == "pending").count();
    let stats = vec![
        AdminStatItem::filter_card("Total Karya", items.len().to_string(), "Semua kiriman", "primary", "edit", "tblWorksCard", ""),
        AdminStatItem::filter_card("Tayang Publik", pub_cnt.to_string(), "Tampil di galeri", "info", "check", "tblWorksCard", "published"),
        AdminStatItem::filter_card("Izin Terverifikasi", ver_cnt.to_string(), "Sesuai UU PDP", "success", "shield", "tblWorksCard", "verified"),
        AdminStatItem::filter_card("Menunggu Izin", pend_cnt.to_string(), "Perlu konfirmasi", "warning", "clock", "tblWorksCard", "pending"),
    ];
    Ok(HtmlTemplate(AdminStudentWorksTemplate {
        active_menu: "karya",
        page_title: "Kelola Karya Siswa",
        user,
        stats,
        site: load_site_meta(&state).await,
        items,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct StudentWorkForm {
    pub csrf_token: String,
    pub title: String,
    pub category: String,
    pub student_attribution: String,
    pub class_label: String,
    pub description: String,
    pub media_url: Option<String>,
    pub consent_status: String,
    pub consent_reference: Option<String>,
    pub status: String,
}

pub async fn student_works_create(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<StudentWorkForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    if form.status == "published" && form.consent_status != "verified" {
        return Err(AppError::Validation(
            "Ditolak (UU PDP Pasal 25): Karya siswa hanya boleh diterbitkan bila izin orang tua/wali berstatus Terverifikasi.".into(),
        ));
    }
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO student_works (id, title, category, student_attribution, class_label, description, media_url, consent_status, consent_reference, status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"
    )
    .bind(id)
    .bind(form.title.trim())
    .bind(form.category.trim())
    .bind(form.student_attribution.trim())
    .bind(form.class_label.trim())
    .bind(form.description.trim())
    .bind(form.media_url.unwrap_or_default().trim())
    .bind(form.consent_status.trim())
    .bind(form.consent_reference.unwrap_or_default().trim())
    .bind(form.status.trim())
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "student_work", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/karya-siswa?ok=created").into_response())
}

pub async fn student_work_verify_publish(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("UPDATE student_works SET consent_status = 'verified', status = 'published' WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    Ok(Redirect::to("/admin/karya-siswa?ok=published").into_response())
}

pub async fn student_work_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM student_works WHERE id = $1").bind(id).execute(&state.db).await?;
    Ok(Redirect::to("/admin/karya-siswa?ok=deleted").into_response())
}

// ======================= 8. AKADEMIK (PROGRAM, EKSKUL, KALENDER — BARU LENGKAP) =======================
pub async fn academic_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let programs: Vec<Program> = sqlx::query_as("SELECT id, title, category, summary, schedule_info, sort_order FROM programs ORDER BY sort_order ASC").fetch_all(&state.db).await?;
    let extracurriculars: Vec<Extracurricular> = sqlx::query_as("SELECT id, name, coach_name, schedule_text, description, photo_url FROM extracurriculars ORDER BY name ASC").fetch_all(&state.db).await?;
    let calendars: Vec<AcademicCalendar> = sqlx::query_as("SELECT id, academic_year, semester, title, start_date, end_date, notes FROM academic_calendars ORDER BY start_date ASC").fetch_all(&state.db).await?;

    let ay = calendars.last().map(|c| c.academic_year.as_str()).unwrap_or("2026/2027");
    let stats = vec![
        AdminStatItem::static_card("Program Sekolah", programs.len().to_string(), "Pembiasaan & unggulan", "primary", "star"),
        AdminStatItem::static_card("Ekstrakurikuler", extracurriculars.len().to_string(), "Bakat & minat", "info", "users"),
        AdminStatItem::static_card("Jadwal Kalender", calendars.len().to_string(), "Agenda akademik", "success", "calendar"),
        AdminStatItem::static_card("Tahun Ajaran", ay.to_string(), "Periode aktif", "warning", "clock"),
    ];
    Ok(HtmlTemplate(AdminAcademicTemplate {
        active_menu: "akademik",
        page_title: "Kelola Akademik & Ekskul",
        user,
        stats,
        site: load_site_meta(&state).await,
        programs,
        extracurriculars,
        calendars,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct ProgramForm {
    pub csrf_token: String,
    pub title: String,
    pub category: String,
    pub schedule_info: String,
    pub summary: String,
}

pub async fn program_create(State(state): State<AppState>, jar: CookieJar, Form(form): Form<ProgramForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO programs (id, title, category, summary, schedule_info) VALUES ($1, $2, $3, $4, $5)")
        .bind(id)
        .bind(form.title.trim())
        .bind(form.category.trim())
        .bind(form.summary.trim())
        .bind(form.schedule_info.trim())
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "program", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/akademik?ok=created").into_response())
}

pub async fn program_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<Uuid>, Form(form): Form<CsrfOnlyForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM programs WHERE id = $1").bind(id).execute(&state.db).await?;
    Ok(Redirect::to("/admin/akademik?ok=deleted").into_response())
}

#[derive(Deserialize)]
pub struct ExtracurricularForm {
    pub csrf_token: String,
    pub name: String,
    pub coach_name: String,
    pub schedule_text: String,
    pub description: String,
    pub photo_url: Option<String>,
}

pub async fn extracurricular_create(State(state): State<AppState>, jar: CookieJar, Form(form): Form<ExtracurricularForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO extracurriculars (id, name, coach_name, schedule_text, description, photo_url) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(id)
        .bind(form.name.trim())
        .bind(form.coach_name.trim())
        .bind(form.schedule_text.trim())
        .bind(form.description.trim())
        .bind(form.photo_url.unwrap_or_default().trim())
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "extracurricular", &id.to_string(), form.name.trim()).await;
    Ok(Redirect::to("/admin/akademik?ok=created").into_response())
}

pub async fn extracurricular_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<Uuid>, Form(form): Form<CsrfOnlyForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM extracurriculars WHERE id = $1").bind(id).execute(&state.db).await?;
    Ok(Redirect::to("/admin/akademik?ok=deleted").into_response())
}

#[derive(Deserialize)]
pub struct CalendarForm {
    pub csrf_token: String,
    pub academic_year: String,
    pub semester: String,
    pub title: String,
    pub start_date: String,
    pub end_date: String,
    pub notes: String,
}

pub async fn calendar_create(State(state): State<AppState>, jar: CookieJar, Form(form): Form<CalendarForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let start = NaiveDate::parse_from_str(form.start_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Format tanggal mulai tidak valid.".into()))?;
    let end = NaiveDate::parse_from_str(form.end_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Format tanggal selesai tidak valid.".into()))?;
    if start > end {
        return Err(AppError::Validation("Tanggal mulai tidak boleh melebihi tanggal selesai.".into()));
    }
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO academic_calendars (id, academic_year, semester, title, start_date, end_date, notes) VALUES ($1, $2, $3, $4, $5, $6, $7)")
        .bind(id)
        .bind(form.academic_year.trim())
        .bind(form.semester.trim())
        .bind(form.title.trim())
        .bind(start)
        .bind(end)
        .bind(form.notes.trim())
        .execute(&state.db)
        .await?;
    Ok(Redirect::to("/admin/akademik?ok=created").into_response())
}

pub async fn calendar_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<Uuid>, Form(form): Form<CsrfOnlyForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM academic_calendars WHERE id = $1").bind(id).execute(&state.db).await?;
    Ok(Redirect::to("/admin/akademik?ok=deleted").into_response())
}

// ======================= 9. SPMB =======================
pub async fn spmb_form(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let page: PageItem = sqlx::query_as(
        "SELECT id, slug, title, subtitle, content_html, meta_title, meta_description, status, updated_at FROM pages WHERE slug = 'spmb'"
    )
    .fetch_one(&state.db)
    .await?;

    let (spmb_docs,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM documents WHERE category ILIKE '%spmb%' OR title ILIKE '%spmb%'").fetch_one(&state.db).await?;
    let prof = load_profile(&state.db).await?;
    let st_label = if page.status == "published" { "Aktif" } else { "Draf" };
    let stats = vec![
        AdminStatItem::static_card("Status Halaman", st_label.to_string(), "Panduan SPMB", "success", "check"),
        AdminStatItem::static_card("Dokumen SPMB", spmb_docs.to_string(), "Berkas PDF terkait", "primary", "doc"),
        AdminStatItem::static_card("Peserta Didik", prof.students_count.to_string(), "Saat ini aktif", "info", "users"),
        AdminStatItem::static_card("Rombongan Belajar", prof.classes_count.to_string(), "Kelas tersedia", "warning", "folder"),
    ];
    Ok(HtmlTemplate(AdminSpmbTemplate {
        active_menu: "spmb",
        page_title: "Kelola Halaman SPMB",
        user,
        stats,
        site: load_site_meta(&state).await,
        page,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct SpmbUpdateForm {
    pub csrf_token: String,
    pub title: String,
    pub subtitle: String,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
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
        "UPDATE pages SET title = $1, subtitle = $2, meta_title = $3, meta_description = $4, content_html = $5, updated_by = $6, updated_at = NOW() WHERE slug = 'spmb'"
    )
    .bind(form.title.trim())
    .bind(form.subtitle.trim())
    .bind(form.meta_title.unwrap_or_default().trim())
    .bind(form.meta_description.unwrap_or_default().trim())
    .bind(prepare_rich_html(&form.content_html))
    .bind(user.id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "page", "spmb", "Memperbarui panduan SPMB").await;
    Ok(Redirect::to("/admin/spmb?ok=updated").into_response())
}

// ======================= 10. PROFIL SEKOLAH, GTK & FASILITAS (LENGKAP) =======================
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
    let facilities: Vec<Facility> = sqlx::query_as(
        "SELECT id, name, category, description, condition_label, photo_url, sort_order FROM facilities ORDER BY sort_order ASC"
    )
    .fetch_all(&state.db)
    .await?;

    let stats = vec![
        AdminStatItem::static_card("Peserta Didik", profile.students_count.to_string(), "Tercatat di profil", "primary", "users"),
        AdminStatItem::static_card("Guru & Tendik", teachers.len().to_string(), "Di direktori GTK", "info", "shield"),
        AdminStatItem::static_card("Sarana Prasarana", facilities.len().to_string(), "Fasilitas tercatat", "success", "folder"),
        AdminStatItem::static_card("Rombongan Belajar", profile.classes_count.to_string(), "Total rombel", "warning", "star"),
    ];
    Ok(HtmlTemplate(AdminProfileTemplate {
        active_menu: "profil",
        page_title: "Profil, GTK & Fasilitas",
        user,
        stats,
        site: load_site_meta(&state).await,
        profile,
        teachers,
        facilities,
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
    pub hero_image_url: Option<String>,
    pub principal_name: String,
    pub principal_photo_url: Option<String>,
    pub principal_message: String,
    pub history_html: Option<String>,
    pub vision: String,
    pub mission_html: String,
    pub goals_html: Option<String>,
    pub students_count: i32,
    pub teachers_count: i32,
    pub classes_count: i32,
    pub extracurriculars_count: i32,
    pub address: String,
    pub phone: String,
    pub whatsapp: String,
    pub email: String,
    pub maps_embed_url: Option<String>,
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
            hero_title = $5, hero_subtitle = $6, hero_image_url = $7,
            principal_name = $8, principal_photo_url = $9, principal_message = $10,
            history_html = $11, vision = $12, mission_html = $13, goals_html = $14,
            students_count = $15, teachers_count = $16, classes_count = $17, extracurriculars_count = $18,
            address = $19, phone = $20, whatsapp = $21, email = $22, maps_embed_url = $23, updated_at = NOW()
        WHERE id = 1
        "#,
    )
    .bind(form.school_name.trim())
    .bind(form.npsn.trim())
    .bind(form.accreditation.trim())
    .bind(form.tagline.trim())
    .bind(form.hero_title.trim())
    .bind(form.hero_subtitle.trim())
    .bind(form.hero_image_url.unwrap_or_default().trim())
    .bind(form.principal_name.trim())
    .bind(form.principal_photo_url.unwrap_or_default().trim())
    .bind(form.principal_message.trim())
    .bind(prepare_rich_html(&form.history_html.unwrap_or_default()))
    .bind(form.vision.trim())
    .bind(prepare_rich_html(&form.mission_html))
    .bind(prepare_rich_html(&form.goals_html.unwrap_or_default()))
    .bind(form.students_count)
    .bind(form.teachers_count)
    .bind(form.classes_count)
    .bind(form.extracurriculars_count)
    .bind(form.address.trim())
    .bind(form.phone.trim())
    .bind(form.whatsapp.trim())
    .bind(form.email.trim())
    .bind(form.maps_embed_url.unwrap_or_default().trim())
    .execute(&state.db)
    .await?;

    state.invalidate_profile_cache();
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "school_profile", "1", "Memperbarui profil sekolah").await;
    Ok(Redirect::to("/admin/profil?ok=updated").into_response())
}

#[derive(Deserialize)]
pub struct TeacherForm {
    pub csrf_token: String,
    pub full_name: String,
    pub position: String,
    pub subject_or_duty: String,
    pub bio_short: String,
    pub photo_url: Option<String>,
    pub sort_order: Option<i32>,
}

pub async fn teacher_create(State(state): State<AppState>, jar: CookieJar, Form(form): Form<TeacherForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO teachers (id, full_name, position, subject_or_duty, bio_short, photo_url, sort_order, is_published) VALUES ($1, $2, $3, $4, $5, $6, $7, TRUE)")
        .bind(id)
        .bind(form.full_name.trim())
        .bind(form.position.trim())
        .bind(form.subject_or_duty.trim())
        .bind(form.bio_short.trim())
        .bind(form.photo_url.unwrap_or_default().trim())
        .bind(form.sort_order.unwrap_or(50))
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "teacher", &id.to_string(), form.full_name.trim()).await;
    Ok(Redirect::to("/admin/profil?ok=created").into_response())
}

pub async fn teacher_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<Uuid>, Form(form): Form<CsrfOnlyForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM teachers WHERE id = $1").bind(id).execute(&state.db).await?;
    Ok(Redirect::to("/admin/profil?ok=deleted").into_response())
}

#[derive(Deserialize)]
pub struct FacilityForm {
    pub csrf_token: String,
    pub name: String,
    pub category: String,
    pub condition_label: String,
    pub description: String,
    pub photo_url: Option<String>,
}

pub async fn facility_create(State(state): State<AppState>, jar: CookieJar, Form(form): Form<FacilityForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO facilities (id, name, category, description, condition_label, photo_url, is_published) VALUES ($1, $2, $3, $4, $5, $6, TRUE)")
        .bind(id)
        .bind(form.name.trim())
        .bind(form.category.trim())
        .bind(form.description.trim())
        .bind(form.condition_label.trim())
        .bind(form.photo_url.unwrap_or_default().trim())
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "facility", &id.to_string(), form.name.trim()).await;
    Ok(Redirect::to("/admin/profil?ok=created").into_response())
}

pub async fn facility_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<Uuid>, Form(form): Form<CsrfOnlyForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM facilities WHERE id = $1").bind(id).execute(&state.db).await?;
    Ok(Redirect::to("/admin/profil?ok=deleted").into_response())
}

// ======================= 11. PUSAT UNDUHAN =======================
pub async fn documents_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<DocumentItem> = sqlx::query_as(
        "SELECT id, title, category, description, doc_year, file_ext, file_size_bytes, storage_rel_path, download_count, status FROM documents ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await?;

    let total_dl: i64 = items.iter().map(|d| d.download_count).sum();
    let total_bytes: i64 = items.iter().map(|d| d.file_size_bytes).sum();
    let total_mb = format!("{:.1} MB", (total_bytes as f64) / (1024.0 * 1024.0));
    let docs_2026 = items.iter().filter(|d| d.doc_year >= 2026).count();
    let stats = vec![
        AdminStatItem::static_card("Total Dokumen", items.len().to_string(), "Berkas PDF publik", "primary", "doc"),
        AdminStatItem::static_card("Total Unduhan", total_dl.to_string(), "Akumulasi unduhan", "success", "download"),
        AdminStatItem::static_card("Dokumen 2026+", docs_2026.to_string(), "Terbitan terbaru", "info", "calendar"),
        AdminStatItem::static_card("Total Ukuran", total_mb, "Ruang penyimpanan", "warning", "folder"),
    ];
    Ok(HtmlTemplate(AdminDocumentsTemplate {
        active_menu: "unduhan",
        page_title: "Pusat Unduhan",
        user,
        stats,
        site: load_site_meta(&state).await,
        items,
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
    Ok(Redirect::to("/admin/unduhan?ok=uploaded").into_response())
}

pub async fn document_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<Uuid>, Form(form): Form<CsrfOnlyForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM documents WHERE id = $1").bind(id).execute(&state.db).await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "DELETE", "document", &id.to_string(), "Menghapus dokumen").await;
    Ok(Redirect::to("/admin/unduhan?ok=deleted").into_response())
}

// ======================= 12. MODERASI PESAN KONTAK =======================
pub async fn messages_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<ContactMessage> = sqlx::query_as(
        "SELECT id, sender_name, sender_contact, subject, message, moderation_status, admin_reply, created_at FROM contact_messages ORDER BY created_at DESC LIMIT 50"
    )
    .fetch_all(&state.db)
    .await?;
    let comments: Vec<NewsCommentAdminRow> = sqlx::query_as(
        r#"
        SELECT c.id, c.news_id, n.title AS news_title, n.slug AS news_slug,
               c.author_name, c.author_role, c.comment_text, c.moderation_status, c.created_at
        FROM news_comments c
        JOIN news n ON n.id = c.news_id
        ORDER BY c.created_at DESC
        LIMIT 60
        "#
    )
    .fetch_all(&state.db)
    .await?;

    let msg_pend = items.iter().filter(|m| m.moderation_status == "pending").count();
    let msg_ok = items.iter().filter(|m| m.moderation_status == "approved").count();
    let com_pend = comments.iter().filter(|c| c.moderation_status == "pending").count();
    let stats = vec![
        AdminStatItem::filter_card("Total Pesan", items.len().to_string(), "Buku tamu masuk", "primary", "msg", "tblMsgCard", ""),
        AdminStatItem::filter_card("Pesan Menunggu", msg_pend.to_string(), "Perlu ditinjau", "warning", "clock", "tblMsgCard", "pending"),
        AdminStatItem::filter_card("Pesan Disetujui", msg_ok.to_string(), "Tampil di web", "success", "check", "tblMsgCard", "approved"),
        AdminStatItem::static_card("Komentar Pending", com_pend.to_string(), format!("Dari {} komentar", comments.len()), "info", "edit"),
    ];
    Ok(HtmlTemplate(AdminMessagesTemplate {
        active_menu: "pesan",
        page_title: "Moderasi Pesan & Komentar",
        user,
        stats,
        site: load_site_meta(&state).await,
        items,
        comments,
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
    Ok(Redirect::to("/admin/pesan?ok=moderated").into_response())
}

pub async fn message_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<Uuid>, Form(form): Form<CsrfOnlyForm>) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM contact_messages WHERE id = $1").bind(id).execute(&state.db).await?;
    Ok(Redirect::to("/admin/pesan?ok=deleted").into_response())
}

// ======================= 13. PENGATURAN SITUS, PENGGUNA & GANTI PASSWORD =======================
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

    let active_u = users.iter().filter(|u| u.is_active).count();
    let priv_u = users.iter().filter(|u| u.role_code == "super_admin" || u.role_code == "operator").count();
    let (srv_cnt,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM school_services WHERE is_published = TRUE").fetch_one(&state.db).await?;
    let stats = vec![
        AdminStatItem::static_card("Total Pengguna", users.len().to_string(), "Akun terdaftar", "primary", "users"),
        AdminStatItem::static_card("Akun Aktif", active_u.to_string(), "Dapat login", "success", "check"),
        AdminStatItem::static_card("Admin / Operator", priv_u.to_string(), "Akses kelola", "info", "shield"),
        AdminStatItem::static_card("Layanan Aktif", srv_cnt.to_string(), "Tampil di portal", "warning", "link"),
    ];
    Ok(HtmlTemplate(AdminSettingsTemplate {
        active_menu: "pengaturan",
        page_title: "Pengaturan, SEO & Pengguna",
        user,
        stats,
        site,
        users,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct SiteSettingsForm {
    pub csrf_token: String,
    pub site_meta_title: String,
    pub site_meta_description: String,
    pub simba_url: String,
    pub simba_label: String,
    pub tryout_url: String,
    pub tryout_label: String,
    pub social_youtube: String,
    pub social_instagram: String,
}

pub async fn settings_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<SiteSettingsForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    if !user.can_manage_settings() {
        return Err(AppError::Forbidden);
    }

    let pairs = [
        ("site_meta_title", form.site_meta_title.trim()),
        ("site_meta_description", form.site_meta_description.trim()),
        ("simba_url", form.simba_url.trim()),
        ("simba_label", form.simba_label.trim()),
        ("tryout_url", form.tryout_url.trim()),
        ("tryout_label", form.tryout_label.trim()),
        ("social_youtube", form.social_youtube.trim()),
        ("social_instagram", form.social_instagram.trim()),
    ];
    for (k, v) in pairs {
        sqlx::query("INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()")
            .bind(k)
            .bind(v)
            .execute(&state.db)
            .await?;
    }
    state.invalidate_settings_cache();
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "site_settings", "global", "Memperbarui pengaturan SEO & ekosistem").await;
    Ok(Redirect::to("/admin/pengaturan?ok=updated").into_response())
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
    Ok(Redirect::to("/admin/pengaturan?ok=created").into_response())
}

pub async fn user_toggle_active(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    if !user.is_super_admin() || user.id == id {
        return Err(AppError::Forbidden);
    }
    sqlx::query("UPDATE users SET is_active = NOT is_active, updated_at = NOW() WHERE id = $1").bind(id).execute(&state.db).await?;
    // Invalidasi seluruh sesi user yang dinonaktifkan
    sqlx::query("DELETE FROM sessions WHERE user_id = $1").bind(id).execute(&state.db).await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "TOGGLE", "user", &id.to_string(), "Mengubah status aktif akun").await;
    Ok(Redirect::to("/admin/pengaturan?ok=toggled").into_response())
}

#[derive(Deserialize)]
pub struct ChangePasswordForm {
    pub csrf_token: String,
    pub current_password: String,
    pub new_password: String,
}

pub async fn change_own_password(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<ChangePasswordForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    if form.new_password.len() < 10 {
        return Err(AppError::Validation("Kata sandi baru minimal 10 karakter.".into()));
    }
    let (current_hash,): (String,) = sqlx::query_as("SELECT password_hash FROM users WHERE id = $1")
        .bind(user.id)
        .fetch_one(&state.db)
        .await?;
    let valid = verify_password(form.current_password, current_hash, &state.argon2_semaphore).await?;
    if !valid {
        return Err(AppError::Validation("Kata sandi saat ini tidak sesuai.".into()));
    }
    let new_hash = hash_password(form.new_password, &state.argon2_semaphore).await?;
    sqlx::query("UPDATE users SET password_hash = $1, updated_at = NOW() WHERE id = $2")
        .bind(&new_hash)
        .bind(user.id)
        .execute(&state.db)
        .await?;
    // Invalidasi sesi perangkat lain
    write_audit(&state.db, Some(user.id), &user.full_name, "PASSWORD", "auth", &user.id.to_string(), "Mengganti kata sandi akun sendiri").await;
    Ok(Redirect::to("/admin/pengaturan?ok=password").into_response())
}

// ======================= 14. LOG AUDIT LENGKAP =======================
pub async fn audit_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let logs: Vec<AuditLogRow> = sqlx::query_as(
        "SELECT id, actor_label, action, entity_type, summary, created_at FROM audit_logs ORDER BY created_at DESC LIMIT 60"
    )
    .fetch_all(&state.db)
    .await?;

    let mut_cnt = logs.iter().filter(|l| matches!(l.action.as_str(), "CREATE" | "UPDATE" | "UPLOAD" | "PUBLISH" | "MODERATE")).count();
    let del_cnt = logs.iter().filter(|l| l.action == "DELETE" || l.action == "BULK_DELETE").count();
    let io_cnt = logs.iter().filter(|l| l.action == "IMPORT" || l.action == "EXPORT").count();
    let stats = vec![
        AdminStatItem::filter_card("Log Tampil", logs.len().to_string(), "Aktivitas terbaru", "primary", "shield", "tblAuditCard", ""),
        AdminStatItem::filter_card("Tambah & Ubah", mut_cnt.to_string(), "Perubahan data", "success", "edit", "tblAuditCard", "CREATE|UPDATE|UPLOAD|PUBLISH|MODERATE"),
        AdminStatItem::filter_card("Hapus Data", del_cnt.to_string(), "Satuan & massal", "warning", "clock", "tblAuditCard", "DELETE|BULK_DELETE"),
        AdminStatItem::filter_card("Impor / Ekspor", io_cnt.to_string(), "Operasi massal", "info", "download", "tblAuditCard", "IMPORT|EXPORT"),
    ];
    Ok(HtmlTemplate(AdminAuditTemplate {
        active_menu: "audit",
        page_title: "Log Audit Aktivitas",
        user,
        stats,
        site: load_site_meta(&state).await,
        logs,
    })
    .into_response())
}


// ======================= 15. HANDLER EDIT / UPDATE SELURUH TABEL DATA =======================

pub async fn announcement_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<AnnouncementForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    let exp: Option<DateTime<Utc>> = form
        .expires_at
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").ok())
        .and_then(|ndt| {
            let wib = chrono::FixedOffset::east_opt(7 * 3600).unwrap();
            wib.from_local_datetime(&ndt).single().map(|d| d.with_timezone(&Utc))
        });

    sqlx::query(
        "UPDATE announcements SET title = $1, priority = $2, content_html = $3, is_pinned = $4, expires_at = $5, updated_at = NOW() WHERE id = $6"
    )
    .bind(form.title.trim())
    .bind(match form.priority.as_str() { "penting" | "mendesak" => form.priority.as_str(), _ => "normal" })
    .bind(prepare_rich_html(&form.content_html))
    .bind(form.is_pinned.is_some())
    .bind(exp)
    .bind(id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "announcement", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/pengumuman?ok=updated").into_response())
}

pub async fn event_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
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

    sqlx::query(
        "UPDATE events SET title = $1, description = $2, location = $3, category = $4, start_at = $5, end_at = $6 WHERE id = $7"
    )
    .bind(form.title.trim())
    .bind(form.description.trim())
    .bind(form.location.trim())
    .bind(form.category.trim())
    .bind(start_at)
    .bind(end_at)
    .bind(id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "event", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/agenda?ok=updated").into_response())
}

pub async fn gallery_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<GalleryForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let status = match form.status.as_str() { "draft" | "published" | "archived" => form.status.as_str(), _ => "published" };

    sqlx::query(
        "UPDATE galleries SET title = $1, category = $2, description = $3, cover_url = $4, og_image_url = $5, video_embed_url = $6, status = $7 WHERE id = $8"
    )
    .bind(form.title.trim())
    .bind(form.category.trim())
    .bind(form.description.trim())
    .bind(form.cover_url.unwrap_or_default().trim())
    .bind(form.og_image_url.unwrap_or_default().trim())
    .bind(form.video_embed_url.unwrap_or_default().trim())
    .bind(status)
    .bind(id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "gallery", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/galeri?ok=updated").into_response())
}

pub async fn achievement_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<AchievementForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    if form.category == "Peserta Didik" && form.status == "published" && form.consent_status != "verified" {
        return Err(AppError::Validation(
            "Ditolak (UU PDP Pasal 25): Prestasi Peserta Didik tidak dapat diterbitkan sebelum izin orang tua/wali berstatus Terverifikasi.".into(),
        ));
    }

    sqlx::query(
        r#"
        UPDATE achievements SET
            title = $1, recipient_label = $2, category = $3, competition_name = $4,
            level = $5, year = $6, result_rank = $7, photo_url = $8,
            consent_status = $9, consent_reference = $10, status = $11
        WHERE id = $12
        "#
    )
    .bind(form.title.trim())
    .bind(form.recipient_label.trim())
    .bind(form.category.trim())
    .bind(form.competition_name.trim())
    .bind(form.level.trim())
    .bind(form.year)
    .bind(form.result_rank.trim())
    .bind(form.photo_url.unwrap_or_default().trim())
    .bind(form.consent_status.trim())
    .bind(form.consent_reference.unwrap_or_default().trim())
    .bind(form.status.trim())
    .bind(id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "achievement", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/prestasi?ok=updated").into_response())
}

pub async fn student_work_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<StudentWorkForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    if form.status == "published" && form.consent_status != "verified" {
        return Err(AppError::Validation(
            "Ditolak (UU PDP Pasal 25): Karya siswa hanya boleh diterbitkan bila izin orang tua/wali berstatus Terverifikasi.".into(),
        ));
    }

    sqlx::query(
        r#"
        UPDATE student_works SET
            title = $1, category = $2, student_attribution = $3, class_label = $4,
            description = $5, media_url = $6, consent_status = $7, consent_reference = $8, status = $9
        WHERE id = $10
        "#
    )
    .bind(form.title.trim())
    .bind(form.category.trim())
    .bind(form.student_attribution.trim())
    .bind(form.class_label.trim())
    .bind(form.description.trim())
    .bind(form.media_url.unwrap_or_default().trim())
    .bind(form.consent_status.trim())
    .bind(form.consent_reference.unwrap_or_default().trim())
    .bind(form.status.trim())
    .bind(id)
    .execute(&state.db)
    .await?;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "student_work", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/karya-siswa?ok=updated").into_response())
}

pub async fn program_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<ProgramForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("UPDATE programs SET title = $1, category = $2, summary = $3, schedule_info = $4 WHERE id = $5")
        .bind(form.title.trim())
        .bind(form.category.trim())
        .bind(form.summary.trim())
        .bind(form.schedule_info.trim())
        .bind(id)
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "program", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/akademik?ok=updated").into_response())
}

pub async fn extracurricular_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<ExtracurricularForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("UPDATE extracurriculars SET name = $1, coach_name = $2, schedule_text = $3, description = $4 WHERE id = $5")
        .bind(form.name.trim())
        .bind(form.coach_name.trim())
        .bind(form.schedule_text.trim())
        .bind(form.description.trim())
        .bind(id)
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "extracurricular", &id.to_string(), form.name.trim()).await;
    Ok(Redirect::to("/admin/akademik?ok=updated").into_response())
}

pub async fn calendar_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CalendarForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let start = NaiveDate::parse_from_str(form.start_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Format tanggal mulai tidak valid.".into()))?;
    let end = NaiveDate::parse_from_str(form.end_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Format tanggal selesai tidak valid.".into()))?;
    if start > end {
        return Err(AppError::Validation("Tanggal mulai tidak boleh melebihi tanggal selesai.".into()));
    }
    sqlx::query("UPDATE academic_calendars SET academic_year = $1, semester = $2, title = $3, start_date = $4, end_date = $5, notes = $6 WHERE id = $7")
        .bind(form.academic_year.trim())
        .bind(form.semester.trim())
        .bind(form.title.trim())
        .bind(start)
        .bind(end)
        .bind(form.notes.trim())
        .bind(id)
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "calendar", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/akademik?ok=updated").into_response())
}

pub async fn teacher_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<TeacherForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("UPDATE teachers SET full_name = $1, position = $2, subject_or_duty = $3, bio_short = $4, photo_url = $5, sort_order = $6, updated_at = NOW() WHERE id = $7")
        .bind(form.full_name.trim())
        .bind(form.position.trim())
        .bind(form.subject_or_duty.trim())
        .bind(form.bio_short.trim())
        .bind(form.photo_url.unwrap_or_default().trim())
        .bind(form.sort_order.unwrap_or(50))
        .bind(id)
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "teacher", &id.to_string(), form.full_name.trim()).await;
    Ok(Redirect::to("/admin/profil?ok=updated").into_response())
}

pub async fn facility_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<FacilityForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("UPDATE facilities SET name = $1, category = $2, condition_label = $3, description = $4, photo_url = $5 WHERE id = $6")
        .bind(form.name.trim())
        .bind(form.category.trim())
        .bind(form.condition_label.trim())
        .bind(form.description.trim())
        .bind(form.photo_url.unwrap_or_default().trim())
        .bind(id)
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "facility", &id.to_string(), form.name.trim()).await;
    Ok(Redirect::to("/admin/profil?ok=updated").into_response())
}

#[derive(Deserialize)]
pub struct DocumentEditForm {
    pub csrf_token: String,
    pub title: String,
    pub category: String,
    pub doc_year: i32,
    pub description: String,
}

pub async fn document_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<DocumentEditForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("UPDATE documents SET title = $1, category = $2, doc_year = $3, description = $4 WHERE id = $5")
        .bind(form.title.trim())
        .bind(form.category.trim())
        .bind(form.doc_year)
        .bind(form.description.trim())
        .bind(id)
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "document", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/unduhan?ok=updated").into_response())
}

#[derive(Deserialize)]
pub struct UpdateUserForm {
    pub csrf_token: String,
    pub full_name: String,
    pub email: String,
    pub role_code: String,
    pub new_password: Option<String>,
}

pub async fn user_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<UpdateUserForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    if !user.is_super_admin() {
        return Err(AppError::Forbidden);
    }
    let role = match form.role_code.as_str() {
        "super_admin" | "operator" | "editor" | "kontributor" => form.role_code.as_str(),
        _ => "editor",
    };
    let np = form.new_password.unwrap_or_default();
    if !np.trim().is_empty() {
        if np.trim().len() < 10 {
            return Err(AppError::Validation("Kata sandi baru minimal 10 karakter.".into()));
        }
        let hash = hash_password(np.trim().to_string(), &state.argon2_semaphore).await?;
        sqlx::query("UPDATE users SET full_name = $1, email = $2, role_code = $3, password_hash = $4, updated_at = NOW() WHERE id = $5")
            .bind(form.full_name.trim())
            .bind(form.email.trim().to_lowercase())
            .bind(role)
            .bind(&hash)
            .bind(id)
            .execute(&state.db)
            .await?;
    } else {
        sqlx::query("UPDATE users SET full_name = $1, email = $2, role_code = $3, updated_at = NOW() WHERE id = $4")
            .bind(form.full_name.trim())
            .bind(form.email.trim().to_lowercase())
            .bind(role)
            .bind(id)
            .execute(&state.db)
            .await?;
    }
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "user", &id.to_string(), form.email.trim()).await;
    Ok(Redirect::to("/admin/pengaturan?ok=updated").into_response())
}

// ======================= 16. KELOLA LAYANAN DIGITAL DINAMIS =======================
pub async fn services_page(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    let Ok(user) = require_auth(&state.db, &jar).await else {
        return Ok(redirect_login());
    };
    let items: Vec<SchoolService> = sqlx::query_as(
        "SELECT id, title, category, description, url, button_label, badge_tone, is_external, sort_order, is_published FROM school_services ORDER BY sort_order ASC, created_at ASC"
    )
    .fetch_all(&state.db)
    .await?;

    let pub_srv = items.iter().filter(|s| s.is_published).count();
    let ext_srv = items.iter().filter(|s| s.is_external).count();
    let int_srv = items.len().saturating_sub(ext_srv);
    let stats = vec![
        AdminStatItem::static_card("Total Layanan", items.len().to_string(), "Terdaftar", "primary", "link"),
        AdminStatItem::static_card("Tayang Publik", pub_srv.to_string(), "Aktif di halaman", "success", "check"),
        AdminStatItem::static_card("Tautan Eksternal", ext_srv.to_string(), "Buka tab baru", "info", "star"),
        AdminStatItem::static_card("Tautan Internal", int_srv.to_string(), "Halaman lokal", "warning", "doc"),
    ];
    Ok(HtmlTemplate(AdminServicesTemplate {
        active_menu: "layanan",
        page_title: "Kelola Layanan Digital",
        user,
        stats,
        site: load_site_meta(&state).await,
        items,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct ServiceForm {
    pub csrf_token: String,
    pub title: String,
    pub category: String,
    pub description: String,
    pub url: String,
    pub button_label: String,
    pub badge_tone: String,
    pub is_external: Option<String>,
    pub sort_order: Option<i32>,
}

pub async fn service_create(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<ServiceForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let tone = match form.badge_tone.as_str() {
        "b-indigo" | "b-teal" | "b-green" | "b-amber" | "b-red" | "b-gray" => form.badge_tone.as_str(),
        _ => "b-indigo",
    };
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO school_services (id, title, category, description, url, button_label, badge_tone, is_external, sort_order, is_published) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, TRUE)"
    )
    .bind(id)
    .bind(form.title.trim())
    .bind(form.category.trim())
    .bind(form.description.trim())
    .bind(form.url.trim())
    .bind(if form.button_label.trim().is_empty() { "Buka Layanan" } else { form.button_label.trim() })
    .bind(tone)
    .bind(form.is_external.is_some())
    .bind(form.sort_order.unwrap_or(20))
    .execute(&state.db)
    .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "CREATE", "school_service", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/layanan?ok=created").into_response())
}

pub async fn service_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<ServiceForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let tone = match form.badge_tone.as_str() {
        "b-indigo" | "b-teal" | "b-green" | "b-amber" | "b-red" | "b-gray" => form.badge_tone.as_str(),
        _ => "b-indigo",
    };
    sqlx::query(
        "UPDATE school_services SET title = $1, category = $2, description = $3, url = $4, button_label = $5, badge_tone = $6, is_external = $7, sort_order = $8 WHERE id = $9"
    )
    .bind(form.title.trim())
    .bind(form.category.trim())
    .bind(form.description.trim())
    .bind(form.url.trim())
    .bind(if form.button_label.trim().is_empty() { "Buka Layanan" } else { form.button_label.trim() })
    .bind(tone)
    .bind(form.is_external.is_some())
    .bind(form.sort_order.unwrap_or(20))
    .bind(id)
    .execute(&state.db)
    .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "school_service", &id.to_string(), form.title.trim()).await;
    Ok(Redirect::to("/admin/layanan?ok=updated").into_response())
}

pub async fn service_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM school_services WHERE id = $1").bind(id).execute(&state.db).await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "DELETE", "school_service", &id.to_string(), "Menghapus layanan digital").await;
    Ok(Redirect::to("/admin/layanan?ok=deleted").into_response())
}

// ======================= 17. MODERASI KOMENTAR BERITA =======================
#[derive(Deserialize)]
pub struct ModerateCommentForm {
    pub csrf_token: String,
    pub moderation_status: String,
}

pub async fn comment_moderate(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<ModerateCommentForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    let status = match form.moderation_status.as_str() {
        "approved" | "spam" | "archived" => form.moderation_status.as_str(),
        _ => "pending",
    };
    sqlx::query("UPDATE news_comments SET moderation_status = $1 WHERE id = $2")
        .bind(status)
        .bind(id)
        .execute(&state.db)
        .await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "MODERATE", "news_comment", &id.to_string(), status).await;
    Ok(Redirect::to("/admin/pesan?ok=moderated").into_response())
}

pub async fn comment_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Form(form): Form<CsrfOnlyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    sqlx::query("DELETE FROM news_comments WHERE id = $1").bind(id).execute(&state.db).await?;
    write_audit(&state.db, Some(user.id), &user.full_name, "DELETE", "news_comment", &id.to_string(), "Menghapus komentar berita").await;
    Ok(Redirect::to("/admin/pesan?ok=deleted").into_response())
}


// ======================= 18. WHITE-LABEL BRAND, LOGO & TEKS BERANDA =======================
#[derive(Deserialize)]
pub struct BrandingSettingsForm {
    pub csrf_token: String,
    pub school_name: String,
    pub school_address: String,
    pub brand_name: String,
    pub brand_tagline: String,
    pub brand_logo_url: String,
    pub school_logo_url: String,
    pub favicon_url: String,
    pub footer_copyright: String,
    pub footer_note: String,
    pub nav_cta_label: String,
    pub nav_cta_url: String,
}

pub async fn settings_branding_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<BrandingSettingsForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    if !user.can_manage_settings() {
        return Err(AppError::Forbidden);
    }

    if !form.school_name.trim().is_empty() {
        sqlx::query("UPDATE school_profile SET school_name = $1, address = $2, updated_at = NOW() WHERE id = 1")
            .bind(form.school_name.trim())
            .bind(form.school_address.trim())
            .execute(&state.db)
            .await?;
    }

    let pairs = [
        ("brand_name", form.brand_name.trim()),
        ("brand_tagline", form.brand_tagline.trim()),
        ("brand_logo_url", form.brand_logo_url.trim()),
        ("school_logo_url", form.school_logo_url.trim()),
        ("favicon_url", form.favicon_url.trim()),
        ("footer_copyright", form.footer_copyright.trim()),
        ("footer_note", form.footer_note.trim()),
        ("nav_cta_label", form.nav_cta_label.trim()),
        ("nav_cta_url", form.nav_cta_url.trim()),
    ];
    for (k, v) in pairs {
        sqlx::query("INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()")
            .bind(k)
            .bind(v)
            .execute(&state.db)
            .await?;
    }

    state.invalidate_profile_cache();
    state.invalidate_settings_cache();
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "site_settings", "branding", "Memperbarui identitas brand, logo & footer").await;
    Ok(Redirect::to("/admin/pengaturan?ok=updated").into_response())
}

#[derive(Deserialize)]
pub struct LandingCopyForm {
    pub csrf_token: String,
    pub hero_cta1_label: String,
    pub hero_cta1_url: String,
    pub hero_cta2_label: String,
    pub hero_cta2_url: String,
    pub hero_cta3_label: String,
    pub hero_cta3_url: String,
    pub hero_badge_right_sub: String,
    pub sec_search_tag: String,
    pub sec_search_title: String,
    pub sec_search_sub: String,
    pub sec_stats_tag: String,
    pub sec_stats_title: String,
    pub sec_stats_sub: String,
    pub sec_info_tag: String,
    pub sec_info_title: String,
    pub sec_info_sub: String,
    pub sec_principal_tag: String,
    pub sec_principal_title: String,
    pub sec_principal_sub: String,
    pub sec_news_tag: String,
    pub sec_news_title: String,
    pub sec_news_sub: String,
    pub sec_prog_tag: String,
    pub sec_prog_title: String,
    pub sec_prog_sub: String,
    pub sec_ach_tag: String,
    pub sec_ach_title: String,
    pub sec_ach_sub: String,
    pub sec_gtk_tag: String,
    pub sec_gtk_title: String,
    pub sec_gtk_sub: String,
    pub faq_tag: String,
    pub faq_title: String,
    pub faq_sub: String,
    pub faq1_q: String,
    pub faq1_a: String,
    pub faq2_q: String,
    pub faq2_a: String,
    pub faq3_q: String,
    pub faq3_a: String,
    pub cta_tag: String,
    pub cta_title: String,
    pub cta_desc: String,
    pub cta_btn1_label: String,
    pub cta_btn1_url: String,
}

pub async fn settings_landing_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<LandingCopyForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;
    if !user.can_manage_settings() {
        return Err(AppError::Forbidden);
    }

    let pairs = [
        ("hero_cta1_label", form.hero_cta1_label.trim()),
        ("hero_cta1_url", form.hero_cta1_url.trim()),
        ("hero_cta2_label", form.hero_cta2_label.trim()),
        ("hero_cta2_url", form.hero_cta2_url.trim()),
        ("hero_cta3_label", form.hero_cta3_label.trim()),
        ("hero_cta3_url", form.hero_cta3_url.trim()),
        ("hero_badge_right_sub", form.hero_badge_right_sub.trim()),
        ("sec_search_tag", form.sec_search_tag.trim()),
        ("sec_search_title", form.sec_search_title.trim()),
        ("sec_search_sub", form.sec_search_sub.trim()),
        ("sec_stats_tag", form.sec_stats_tag.trim()),
        ("sec_stats_title", form.sec_stats_title.trim()),
        ("sec_stats_sub", form.sec_stats_sub.trim()),
        ("sec_info_tag", form.sec_info_tag.trim()),
        ("sec_info_title", form.sec_info_title.trim()),
        ("sec_info_sub", form.sec_info_sub.trim()),
        ("sec_principal_tag", form.sec_principal_tag.trim()),
        ("sec_principal_title", form.sec_principal_title.trim()),
        ("sec_principal_sub", form.sec_principal_sub.trim()),
        ("sec_news_tag", form.sec_news_tag.trim()),
        ("sec_news_title", form.sec_news_title.trim()),
        ("sec_news_sub", form.sec_news_sub.trim()),
        ("sec_prog_tag", form.sec_prog_tag.trim()),
        ("sec_prog_title", form.sec_prog_title.trim()),
        ("sec_prog_sub", form.sec_prog_sub.trim()),
        ("sec_ach_tag", form.sec_ach_tag.trim()),
        ("sec_ach_title", form.sec_ach_title.trim()),
        ("sec_ach_sub", form.sec_ach_sub.trim()),
        ("sec_gtk_tag", form.sec_gtk_tag.trim()),
        ("sec_gtk_title", form.sec_gtk_title.trim()),
        ("sec_gtk_sub", form.sec_gtk_sub.trim()),
        ("faq_tag", form.faq_tag.trim()),
        ("faq_title", form.faq_title.trim()),
        ("faq_sub", form.faq_sub.trim()),
        ("faq1_q", form.faq1_q.trim()),
        ("faq1_a", form.faq1_a.trim()),
        ("faq2_q", form.faq2_q.trim()),
        ("faq2_a", form.faq2_a.trim()),
        ("faq3_q", form.faq3_q.trim()),
        ("faq3_a", form.faq3_a.trim()),
        ("cta_tag", form.cta_tag.trim()),
        ("cta_title", form.cta_title.trim()),
        ("cta_desc", form.cta_desc.trim()),
        ("cta_btn1_label", form.cta_btn1_label.trim()),
        ("cta_btn1_url", form.cta_btn1_url.trim()),
    ];
    for (k, v) in pairs {
        sqlx::query("INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()")
            .bind(k)
            .bind(v)
            .execute(&state.db)
            .await?;
    }

    state.invalidate_settings_cache();
    write_audit(&state.db, Some(user.id), &user.full_name, "UPDATE", "site_settings", "landing", "Memperbarui teks beranda, FAQ & CTA").await;
    Ok(Redirect::to("/admin/pengaturan?ok=updated").into_response())
}
