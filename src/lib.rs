pub mod config;
pub mod db;
pub mod errors;
pub mod middleware;
pub mod models;
pub mod modules;
pub mod security;
pub mod state;
pub mod tabular;
pub mod templates;

use axum::{
    extract::{DefaultBodyLimit, Request},
    http::{header, HeaderValue, Method, StatusCode},
    middleware::{self as axum_mw, Next},
    response::Response,
    routing::{get, post},
    Router,
};
use tower_http::{
    compression::CompressionLayer,
    services::ServeDir,
    trace::TraceLayer,
};

use crate::{modules::{admin, api, auth, public, tabular_ops}, state::AppState};

pub fn build_router(state: AppState) -> Router {
    let static_service = ServeDir::new(&state.config.static_dir);
    let media_service = ServeDir::new(&state.config.upload_public_dir);

    Router::new()
        // === Public SSR Routes ===
        .route("/", get(public::home))
        .route("/profil", get(public::profile_page))
        .route("/akademik", get(public::academic_page))
        .route("/spmb", get(public::spmb_page))
        .route("/berita", get(public::news_list))
        .route("/berita/:slug", get(public::news_detail))
        .route("/berita/:slug/komentar", post(public::submit_news_comment))
        .route("/pengumuman", get(public::announcements_page))
        .route("/agenda", get(public::events_page))
        .route("/prestasi", get(public::achievements_page))
        .route("/galeri", get(public::galleries_page))
        .route("/galeri/:slug", get(public::gallery_detail))
        .route("/karya-siswa", get(public::student_works_page))
        .route("/unduhan", get(public::documents_page))
        .route("/unduhan/:id/file", get(public::download_document))
        .route("/layanan", get(public::services_page))
        .route("/kontak", get(public::contact_page).post(public::submit_contact))
        .route("/cari", get(public::search_page))
        // === SEO & Health ===
        .route("/robots.txt", get(public::robots_txt))
        .route("/sitemap.xml", get(public::sitemap_xml))
        .route("/rss.xml", get(public::rss_xml))
        .route("/health/live", get(public::health_live))
        .route("/health/ready", get(public::health_ready))
        // === Auth ===
        .route("/admin/login", get(auth::login_page).post(auth::login_submit))
        .route("/admin/logout", post(auth::logout_submit))
        // === Admin Vuexy SSR Routes (Full CRUD: Create, Read, Update, Delete) ===
        .route("/admin", get(admin::dashboard))
        .route("/admin/berita", get(admin::news_list).post(admin::news_save))
        .route("/admin/berita/baru", get(admin::news_new_form))
        .route("/admin/berita/:id/edit", get(admin::news_edit_form))
        .route("/admin/berita/:id/hapus", post(admin::news_delete))
        .route("/admin/berita/kategori", post(admin::category_create))
        .route("/admin/pengumuman", get(admin::announcements_page).post(admin::announcements_create))
        .route("/admin/pengumuman/:id/edit", post(admin::announcement_update))
        .route("/admin/pengumuman/:id/hapus", post(admin::announcement_delete))
        .route("/admin/pengumuman/:id/pin", post(admin::announcement_toggle_pin))
        .route("/admin/agenda", get(admin::events_page).post(admin::events_create))
        .route("/admin/agenda/:id/edit", post(admin::event_update))
        .route("/admin/agenda/:id/hapus", post(admin::event_delete))
        .route("/admin/galeri", get(admin::galleries_page).post(admin::gallery_create))
        .route("/admin/galeri/:id", get(admin::gallery_detail).post(admin::gallery_image_add))
        .route("/admin/galeri/:id/edit", post(admin::gallery_update))
        .route("/admin/galeri/:id/hapus", post(admin::gallery_delete))
        .route("/admin/galeri/:gallery_id/foto/:img_id/hapus", post(admin::gallery_image_delete))
        .route("/admin/prestasi", get(admin::achievements_page).post(admin::achievements_create))
        .route("/admin/prestasi/:id/edit", post(admin::achievement_update))
        .route("/admin/prestasi/:id/publish", post(admin::achievement_verify_publish))
        .route("/admin/prestasi/:id/hapus", post(admin::achievement_delete))
        .route("/admin/karya-siswa", get(admin::student_works_page).post(admin::student_works_create))
        .route("/admin/karya-siswa/:id/edit", post(admin::student_work_update))
        .route("/admin/karya-siswa/:id/publish", post(admin::student_work_verify_publish))
        .route("/admin/karya-siswa/:id/hapus", post(admin::student_work_delete))
        .route("/admin/akademik", get(admin::academic_page))
        .route("/admin/akademik/program", post(admin::program_create))
        .route("/admin/akademik/program/:id/edit", post(admin::program_update))
        .route("/admin/akademik/program/:id/hapus", post(admin::program_delete))
        .route("/admin/akademik/ekskul", post(admin::extracurricular_create))
        .route("/admin/akademik/ekskul/:id/edit", post(admin::extracurricular_update))
        .route("/admin/akademik/ekskul/:id/hapus", post(admin::extracurricular_delete))
        .route("/admin/akademik/kalender", post(admin::calendar_create))
        .route("/admin/akademik/kalender/:id/edit", post(admin::calendar_update))
        .route("/admin/akademik/kalender/:id/hapus", post(admin::calendar_delete))
        .route("/admin/layanan", get(admin::services_page).post(admin::service_create))
        .route("/admin/layanan/:id/edit", post(admin::service_update))
        .route("/admin/layanan/:id/hapus", post(admin::service_delete))
        .route("/admin/spmb", get(admin::spmb_form).post(admin::spmb_update))
        .route("/admin/profil", get(admin::profile_form).post(admin::profile_update))
        .route("/admin/profil/gtk", post(admin::teacher_create))
        .route("/admin/profil/gtk/:id/edit", post(admin::teacher_update))
        .route("/admin/profil/gtk/:id/hapus", post(admin::teacher_delete))
        .route("/admin/profil/fasilitas", post(admin::facility_create))
        .route("/admin/profil/fasilitas/:id/edit", post(admin::facility_update))
        .route("/admin/profil/fasilitas/:id/hapus", post(admin::facility_delete))
        .route("/admin/unduhan", get(admin::documents_page).post(admin::documents_upload))
        .route("/admin/unduhan/:id/edit", post(admin::document_update))
        .route("/admin/unduhan/:id/hapus", post(admin::document_delete))
        .route("/admin/pesan", get(admin::messages_page))
        .route("/admin/pesan/:id/moderasi", post(admin::message_moderate))
        .route("/admin/pesan/:id/hapus", post(admin::message_delete))
        .route("/admin/komentar/:id/moderasi", post(admin::comment_moderate))
        .route("/admin/komentar/:id/hapus", post(admin::comment_delete))
        .route("/admin/pengaturan", get(admin::settings_page).post(admin::settings_update))
        .route("/admin/pengaturan/branding", post(admin::settings_branding_update))
        .route("/admin/pengaturan/beranda", post(admin::settings_landing_update))
        .route("/admin/pengguna", post(admin::users_create))
        .route("/admin/pengguna/:id/edit", post(admin::user_update))
        .route("/admin/pengguna/:id/toggle", post(admin::user_toggle_active))
        .route("/admin/akun/password", post(admin::change_own_password))
        .route("/admin/audit", get(admin::audit_page))
        // === Import Massal, Template, Ekspor Excel/CSV & Bulk Delete ===
        .route("/api/v1/admin/template/:entity", get(tabular_ops::download_import_template))
        .route("/api/v1/admin/import/:entity", post(tabular_ops::import_entity_bulk))
        .route("/api/v1/admin/export/:entity", get(tabular_ops::export_entity_data))
        .route("/api/v1/admin/bulk-delete/:entity", post(tabular_ops::bulk_delete_entity))
        .route("/api/v1/admin/galeri/:id/photos", post(tabular_ops::gallery_photos_bulk_add))
        // === Versioned REST API ===
        .route("/api/v1/public/news", get(api::public_news_json))
        .route("/api/v1/admin/media/upload", post(api::admin_media_upload))
        // === Local Fallback Static/Media ===
        .nest_service("/static", static_service)
        .nest_service("/media", media_service)
        .layer(axum_mw::from_fn(cache_headers_middleware))
        .layer(DefaultBodyLimit::max(16 * 1024 * 1024))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn cache_headers_middleware(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let query = req.uri().query().unwrap_or("").to_string();
    let has_session_cookie = req
        .headers()
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.contains("sdn2_sid="))
        .unwrap_or(false);

    let mut resp = next.run(req).await;

    if resp.headers().contains_key(header::CACHE_CONTROL) {
        return resp;
    }

    let cc_val: Option<&'static str> = if path.starts_with("/static/") {
        if resp.status() == StatusCode::OK {
            Some("public, max-age=2592000, immutable")
        } else {
            None
        }
    } else if path.starts_with("/media/") {
        if resp.status() == StatusCode::OK {
            Some("public, max-age=2592000")
        } else {
            None
        }
    } else if path.starts_with("/admin")
        || path.starts_with("/api/")
        || path.starts_with("/health/")
        || path == "/kontak"
        || path == "/cari"
        || (path.starts_with("/unduhan/") && path.ends_with("/file"))
    {
        Some("no-store, private")
    } else if method == Method::GET
        && resp.status() == StatusCode::OK
        && !has_session_cookie
        && !query.contains("komentar=")
    {
        Some("public, max-age=30, s-maxage=120, stale-while-revalidate=300")
    } else {
        None
    };

    if let Some(val) = cc_val {
        resp.headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static(val));
    }
    resp
}
