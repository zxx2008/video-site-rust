use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    body::Body,
};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs;

use crate::{
    utils::AppError,
    AppState,
};

pub async fn get_thumbnail(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let video = state.db.get_video(id).await?;
    
    let video = match video {
        Some(v) => v,
        None => return Err(AppError::NotFound(format!("Video {} not found", id))),
    };
    
    if let Some(thumb_path) = video.thumbnail_path {
        let thumb_path = PathBuf::from(&thumb_path);
        if thumb_path.exists() {
            let content = fs::read(&thumb_path).await?;
            
            let response = Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "image/jpeg")
                .header(header::CONTENT_LENGTH, content.len())
                .body(Body::from(content))
                .map_err(|e| AppError::Internal(e.to_string()))?;
            
            return Ok(response);
        }
    }
    
    Err(AppError::NotFound("Thumbnail not found".to_string()))
}
