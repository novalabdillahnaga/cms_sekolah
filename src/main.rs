use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use sdn2baderan_portal::{
    build_router,
    config::AppConfig,
    db::{ensure_seed_admin, init_pool},
    state::AppState,
};

#[tokio::main]
async fn main() {
    let env_load = dotenvy::dotenv();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "sdn2baderan_portal=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    if let Err(err) = env_load {
        tracing::warn!("Catatan pembacaan .env: {err} (pastikan nilai berspasi diapit tanda kutip)");
    }

    let config = AppConfig::from_env().unwrap_or_else(|e| {
        tracing::error!("Konfigurasi tidak valid: {e}");
        std::process::exit(1);
    });

    let _ = std::fs::create_dir_all(&config.upload_public_dir);
    let _ = std::fs::create_dir_all(&config.upload_protected_dir);

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .expect("APP_HOST / APP_PORT tidak valid");

    let db = init_pool(&config).await.unwrap_or_else(|e| {
        tracing::error!("Gagal terhubung ke PostgreSQL atau menjalankan migrasi: {e}");
        std::process::exit(1);
    });

    let state = AppState::new(db, config);
    if let Err(e) = ensure_seed_admin(&state).await {
        tracing::warn!("{e}");
    }

    let app = build_router(state);
    let listener = TcpListener::bind(addr)
        .await
        .expect("Gagal bind TCP listener");

    tracing::info!("KABAR SDUBA (SDN 2 Baderan) v2.7.1 berjalan di http://{addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Server berhenti secara tak terduga");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Gagal memasang handler Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Gagal memasang handler SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("Menerima sinyal berhenti, menutup koneksi dengan aman...");
}
