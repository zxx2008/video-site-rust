use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    body::Body,
};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

use crate::{
    utils::*,
    AppState,
};

pub async fn download_video(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    headers: axum::http::HeaderMap,
) -> Result<Response, AppError> {
    let video = state.db.get_video(id).await?;
    
    let video = match video {
        Some(v) => v,
        None => return Err(AppError::NotFound(format!("Video {} not found", id))),
    };
    
    let file_path = PathBuf::from(&video.storage_path);
    
    if !file_path.exists() {
        return Err(AppError::NotFound("Video file not found".to_string()));
    }
    
    let metadata = fs::metadata(&file_path).await?;
    let file_size = metadata.len();
    
    let range_header = headers.get(header::RANGE).and_then(|h| h.to_str().ok());
    
    let disposition = format!("attachment; filename=\"{}\"", &video.filename);
    
    if let Some(range) = range_header {
        if let Some((start, end)) = parse_range_header(range, file_size) {
            let content_length = end - start + 1;
            
            let mut file = fs::File::open(&file_path).await?;
            file.seek(std::io::SeekFrom::Start(start)).await?;
            
            let mut buffer = vec![0u8; content_length as usize];
            file.read_exact(&mut buffer).await?;
            
            let response = Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, &video.mime_type)
                .header(header::CONTENT_LENGTH, content_length)
                .header(header::CONTENT_RANGE, format!("bytes {}-{}/{}", start, end, file_size))
                .header(header::CONTENT_DISPOSITION, &disposition)
                .header(header::ACCEPT_RANGES, "bytes")
                .body(Body::from(buffer))
                .map_err(|e| AppError::Internal(e.to_string()))?;
            
            return Ok(response);
        }
    }
    
    let file_content = fs::read(&file_path).await?;
    
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, &video.mime_type)
        .header(header::CONTENT_LENGTH, file_size)
        .header(header::CONTENT_DISPOSITION, &disposition)
        .header(header::ACCEPT_RANGES, "bytes")
        .body(Body::from(file_content))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    
    Ok(response)
}
