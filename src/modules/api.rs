use axum::{
    extract::{Multipart, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use axum_extra::extract::CookieJar;
use serde_json::json;
use tokio::fs;
use uuid::Uuid;

use crate::{
    db::write_audit,
    errors::AppError,
    middleware::{require_auth, verify_csrf},
    models::NewsItem,
    security::{detect_image_kind, strip_jpeg_exif, strip_webp_metadata},
    state::AppState,
};

pub async fn public_news_json(State(state): State<AppState>) -> Response {
    let res: Result<Vec<NewsItem>, sqlx::Error> = sqlx::query_as(
        r#"
        SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id,
               c.name AS category_name, n.cover_url, n.og_image_url, n.seo_title, n.seo_description,
               n.status, n.is_featured, n.published_at, n.author_name, n.created_at
        FROM news n LEFT JOIN news_categories c ON c.id = n.category_id
        WHERE n.status = 'published'
        ORDER BY n.published_at DESC NULLS LAST
        LIMIT 20
        "#,
    )
    .fetch_all(&state.db)
    .await;

    match res {
        Ok(items) => (
            StatusCode::OK,
            Json(json!({ "data": items, "meta": { "count": items.len() } })),
        )
            .into_response(),
        Err(e) => AppError::Database(e).into_json_response(),
    }
}

/// Upload gambar WebP/JPG/PNG dari Admin dengan validasi magic bytes + hapus EXIF/GPS
pub async fn admin_media_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    mut multipart: Multipart,
) -> Response {
    let user = match require_auth(&state.db, &jar).await {
        Ok(u) => u,
        Err(e) => return e.into_json_response(),
    };

    let csrf = headers
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if let Err(e) = verify_csrf(&user, csrf) {
        return e.into_json_response();
    }

    let mut folder = String::from("general");
    let mut original_name = String::from("image.webp");
    let mut raw_bytes: Option<Vec<u8>> = None;

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "folder" {
            let val = field.text().await.unwrap_or_default();
            folder = match val.as_str() {
                "news" | "galleries" | "profile" | "achievements" | "student-works" | "branding" | "og" => val,
                _ => "general".into(),
            };
        } else if name == "file" {
            if let Some(fname) = field.file_name() {
                original_name = fname.chars().take(180).collect();
            }
            match field.bytes().await {
                Ok(b) => {
                    if b.len() > state.config.max_upload_image_bytes {
                        return AppError::Validation("Ukuran gambar melebihi batas maksimal 4 MB.".into())
                            .into_json_response();
                    }
                    raw_bytes = Some(b.to_vec());
                }
                Err(_) => {
                    return AppError::Validation("Gagal membaca berkas gambar.".into())
                        .into_json_response();
                }
            }
        }
    }

    let Some(bytes) = raw_bytes else {
        return AppError::Validation("Berkas gambar tidak ditemukan.".into()).into_json_response();
    };

    let Some(ext) = detect_image_kind(&bytes) else {
        return AppError::Validation("Format gambar tidak didukung (hanya WebP, JPG, PNG valid).".into())
            .into_json_response();
    };

    // Sterilisasi metadata EXIF/GPS tanpa re-encode piksel berat
    let sanitized = match ext {
        "webp" => strip_webp_metadata(&bytes),
        "jpg" => strip_jpeg_exif(&bytes),
        _ => bytes,
    };

    let id = Uuid::now_v7();
    let rel_path = format!("{folder}/{id}.{ext}");
    let full_dir = format!("{}/{folder}", state.config.upload_public_dir);
    if let Err(e) = fs::create_dir_all(&full_dir).await {
        return AppError::Internal(format!("Gagal buat direktori upload: {e}")).into_json_response();
    }
    let full_path = format!("{}/{rel_path}", state.config.upload_public_dir);
    if let Err(e) = fs::write(&full_path, &sanitized).await {
        return AppError::Internal(format!("Gagal simpan gambar: {e}")).into_json_response();
    }

    let mime = match ext {
        "webp" => "image/webp",
        "jpg" => "image/jpeg",
        _ => "image/png",
    };

    let _ = sqlx::query(
        "INSERT INTO media_files (id, original_name, storage_rel_path, mime_type, file_size_bytes, visibility, uploaded_by) VALUES ($1, $2, $3, $4, $5, 'public', $6)"
    )
    .bind(id)
    .bind(&original_name)
    .bind(&rel_path)
    .bind(mime)
    .bind(sanitized.len() as i64)
    .bind(user.id)
    .execute(&state.db)
    .await;

    write_audit(&state.db, Some(user.id), &user.full_name, "UPLOAD", "media", &id.to_string(), &rel_path).await;

    (
        StatusCode::CREATED,
        Json(json!({
            "data": {
                "id": id,
                "url": format!("/media/{rel_path}"),
                "size_bytes": sanitized.len()
            }
        })),
    )
        .into_response()
}
