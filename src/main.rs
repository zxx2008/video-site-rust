use axum::{
    routing::{delete, get, post},
    Router,
};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod db;
mod handlers;
mod middleware;
mod models;
mod services;
mod utils;

use db::Database;
use handlers::*;

pub struct AppState {
    pub db: Database,
    pub data_dir: PathBuf,
    pub videos_dir: PathBuf,
    pub thumbs_dir: PathBuf,
    pub chunks_dir: PathBuf,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    info!("Starting VideoHub Backend (Rust)");

    let data_dir = std::env::var("DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/mnt/mydisk/video-site"));

    let videos_dir = data_dir.join("videos");
    let thumbs_dir = data_dir.join("thumbs");
    let chunks_dir = data_dir.join("chunks");

    tokio::fs::create_dir_all(&videos_dir).await?;
    tokio::fs::create_dir_all(&thumbs_dir).await?;
    tokio::fs::create_dir_all(&chunks_dir).await?;

    info!("Data directory: {}", data_dir.display());

    let db_path = data_dir.join("videohub.db");
    let db = Database::new(&db_path).await?;
    info!("Database initialized: {}", db_path.display());

    let state = Arc::new(AppState {
        db,
        data_dir,
        videos_dir,
        thumbs_dir,
        chunks_dir,
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/api/health", get(health_check))
        .route("/api/videos", get(list_videos))
        .route("/api/videos/upload", post(upload_video))
        .route("/api/videos/upload/chunk", post(upload_chunk))
        .route("/api/videos/upload/merge", post(merge_chunks))
        .route("/api/videos/:id", get(get_video))
        .route("/api/videos/:id", delete(delete_video))
        .route("/api/videos/:id/stream", get(stream_video))
        .route("/api/videos/:id/download", get(download_video))
        .route("/api/videos/:id/thumbnail", get(get_thumbnail))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8000));
    info!("Server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> &'static str {
    "ok"
}
