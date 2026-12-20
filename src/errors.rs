use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Data tidak ditemukan")]
    NotFound,
    #[error("Validasi gagal: {0}")]
    Validation(String),
    #[error("Autentikasi diperlukan")]
    Unauthorized,
    #[error("Akses ditolak")]
    Forbidden,
    #[error("Terlalu banyak permintaan, coba lagi nanti")]
    RateLimited,
    #[error("Konflik data: {0}")]
    Conflict(String),
    #[error("Kesalahan database")]
    Database(#[from] sqlx::Error),
    #[error("Kesalahan internal server")]
    Internal(String),
}

impl AppError {
    pub fn into_json_response(self) -> Response {
        let req_id = Uuid::now_v7().to_string();
        let (status, code, msg) = self.classify();
        if status.is_server_error() {
            tracing::error!(request_id = %req_id, error = ?self, "API server error");
        }
        (
            status,
            Json(json!({
                "error": {
                    "code": code,
                    "message": msg,
                    "request_id": req_id
                }
            })),
        )
            .into_response()
    }

    fn classify(&self) -> (StatusCode, &'static str, String) {
        match self {
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                "Halaman atau data yang diminta tidak ditemukan.".into(),
            ),
            AppError::Validation(m) => (StatusCode::UNPROCESSABLE_ENTITY, "VALIDATION_ERROR", m.clone()),
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
                "Silakan masuk terlebih dahulu untuk melanjutkan.".into(),
            ),
            AppError::Forbidden => (
                StatusCode::FORBIDDEN,
                "FORBIDDEN",
                "Anda tidak memiliki izin untuk tindakan ini.".into(),
            ),
            AppError::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMITED",
                "Terlalu banyak percobaan. Silakan tunggu beberapa menit.".into(),
            ),
            AppError::Conflict(m) => (StatusCode::CONFLICT, "CONFLICT", m.clone()),
            AppError::Database(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "Terjadi gangguan saat memproses data.".into(),
            ),
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "Terjadi kesalahan internal pada server.".into(),
            ),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let req_id = Uuid::now_v7().to_string();
        let (status, code, msg) = self.classify();
        if status.is_server_error() {
            tracing::error!(request_id = %req_id, error = ?self, "Server error");
        }
        let html = format!(
            r#"<!doctype html><html lang="id"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{status_code} | SDN 2 Baderan</title><link rel="stylesheet" href="/static/css/vuexy.css"></head><body class="auth-page"><div class="card auth-card"><div class="card-body" style="text-align:center"><span class="badge badge-danger">{code}</span><h1 style="margin-top:0.8rem;font-size:2.2rem">{status_code}</h1><p style="color:var(--vx-text-muted)">{msg}</p><p style="font-size:0.75rem;color:var(--vx-text-light)">Ref: {req_id}</p><a href="/" class="btn btn-primary" style="margin-top:0.6rem">Kembali ke Beranda</a></div></div></body></html>"#,
            status_code = status.as_u16(),
            code = code,
            msg = msg,
            req_id = req_id
        );
        (status, Html(html)).into_response()
    }
}
