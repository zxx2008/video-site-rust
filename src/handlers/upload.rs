use axum::{
    extract::{multipart::Multipart, State},
    http::StatusCode,
    response::IntoResponse,
};
use std::path::Path;
use std::sync::Arc;
use tokio::fs;

use crate::{
    models::*,
    utils::*,
    AppState,
};

pub async fn upload_video(
    State(state): State<Arc<AppState>>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut title = None;
    let mut file_data = None;
    let mut filename = None;
    let mut content_type = None;

    while let Some(mut field) = multipart.next_field().await.map_err(|e| {
        AppError::BadRequest(format!("Failed to read multipart field: {}", e))
    })? {
        let name = field.name().map(|n| n.to_string());
        
        if name.as_deref() == Some("title") {
            let value = field.text().await.map_err(|e| {
                AppError::BadRequest(format!("Failed to read title: {}", e))
            })?;
            if !value.is_empty() {
                title = Some(value);
            }
        } else if name.as_deref() == Some("file") {
            filename = field.file_name().map(|f| f.to_string());
            content_type = field.content_type().map(|c| c.to_string());
            
            let mut data = Vec::new();
            while let Some(chunk) = field.chunk().await.map_err(|e| {
                AppError::BadRequest(format!("Failed to read file chunk: {}", e))
            })? {
                data.extend_from_slice(&chunk);
            }
            file_data = Some(data);
        }
    }

    let file_data = file_data.ok_or_else(|| {
        AppError::BadRequest("No file uploaded".to_string())
    })?;
    
    let filename = filename.ok_or_else(|| {
        AppError::BadRequest("No filename provided".to_string())
    })?;
    
    let content_type = content_type.unwrap_or_else(|| "video/mp4".to_string());
    
    validate_video_file(&filename, &content_type)?;
    
    let title = title.unwrap_or_else(|| {
        Path::new(&filename)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&filename)
            .to_string()
    });
    
    let temp_path = state.data_dir.join("temp_upload.tmp");
    fs::write(&temp_path, &file_data).await?;
    
    let file_size = file_data.len() as i64;
    // Create the video by calling merge module's internal function
    let video = create_video_from_temp(
        &state,
        &title,
        &filename,
        &temp_path,
        &content_type,
        file_size,
    ).await?;
    
    let _ = fs::remove_file(&temp_path).await;
    
    let response = VideoResponse::from(video);
    Ok((StatusCode::CREATED, axum::Json(response)))
}

// Helper function to create video from temp file
async fn create_video_from_temp(
    state: &std::sync::Arc<crate::AppState>,
    title: &str,
    filename: &str,
    temp_path: &std::path::Path,
    mime_type: &str,
    file_size: i64,
) -> Result<crate::models::Video, AppError> {
    use crate::utils::ffmpeg;
    
    let videos_dir = state.data_dir.join("videos");
    let thumbs_dir = state.data_dir.join("thumbs");
    
    tokio::fs::create_dir_all(&videos_dir).await?;
    tokio::fs::create_dir_all(&thumbs_dir).await?;
    
    let timestamp = chrono::Utc::now().timestamp_millis();
    let safe_filename = filename.replace('/', "_").replace('\\', "_");
    let storage_name = format!("{}_{}", timestamp, safe_filename);
    let storage_path = videos_dir.join(&storage_name);
    
    tokio::fs::rename(temp_path, &storage_path).await?;
    
    let metadata = ffmpeg::probe_video(&storage_path).await?;
    
    let video_id = state
        .db
        .create_video(
            title,
            filename,
            storage_path.to_str().unwrap_or(""),
            mime_type,
            file_size,
            &metadata,
        )
        .await?;
    
    let thumbnail_path = thumbs_dir.join(format!("{}.jpg", video_id));
    
    if let Err(e) = ffmpeg::generate_thumbnail(&storage_path, &thumbnail_path, metadata.duration).await {
        tracing::warn!("Failed to generate thumbnail: {}", e);
    } else {
        state
            .db
            .update_thumbnail(video_id, thumbnail_path.to_str().unwrap_or(""))
            .await?;
    }
    
    let video = state
        .db
        .get_video(video_id)
        .await?
        .ok_or_else(|| AppError::Internal("Failed to retrieve created video".to_string()))?;
    
    Ok(video)
}
