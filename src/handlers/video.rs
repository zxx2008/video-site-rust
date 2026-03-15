use axum::{
    extract::{multipart::Multipart, Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    body::Body,
};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt, AsyncSeekExt};

use crate::{
    models::*,
    utils::*,
    AppState,
};

/// Health check endpoint
pub async fn health_check() -> &'static str {
    "ok"
}

/// List videos with pagination
pub async fn list_videos(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ListVideosRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (videos, total) = state.db.list_videos(params.page, params.page_size).await?;
    
    let items: Vec<VideoResponse> = videos.into_iter().map(VideoResponse::from).collect();
    
    let response = ListVideosResponse {
        items,
        total,
        page: params.page,
        page_size: params.page_size,
    };
    
    Ok((StatusCode::OK, axum::Json(response)))
}

/// Get single video by ID
pub async fn get_video(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let video = state.db.get_video(id).await?;
    
    match video {
        Some(v) => {
            let response = VideoResponse::from(v);
            Ok((StatusCode::OK, axum::Json(response)))
        }
        None => Err(AppError::NotFound(format!("Video {} not found", id))),
    }
}

/// Delete video by ID
pub async fn delete_video(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    // Get video info first
    let video = state.db.get_video(id).await?;
    
    if video.is_none() {
        return Err(AppError::NotFound(format!("Video {} not found", id)));
    }
    
    let video = video.unwrap();
    
    // Delete files
    if !video.storage_path.is_empty() {
        let _ = fs::remove_file(&video.storage_path).await;
    }
    
    if let Some(thumb_path) = &video.thumbnail_path {
        let _ = fs::remove_file(thumb_path).await;
    }
    
    // Delete from database
    let deleted = state.db.delete_video(id).await?;
    
    if deleted {
        Ok((StatusCode::OK, axum::Json(serde_json::json!({ "message": "删除成功" }))))
    } else {
        Err(AppError::NotFound(format!("Video {} not found", id)))
    }
}
