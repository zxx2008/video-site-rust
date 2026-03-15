use axum::{
    extract::{State, Json},
    http::StatusCode,
    response::IntoResponse,
};
use std::path::Path;
use std::sync::Arc;
use tokio::fs;
use tokio::io::AsyncWriteExt;

use crate::{
    models::*,
    utils::*,
    AppState,
};

pub async fn merge_chunks(
    State(state): State<Arc<AppState>>,
    Json(request): Json<MergeChunksRequest>,
) -> Result<impl IntoResponse, AppError> {
    let MergeChunksRequest {
        upload_id,
        filename,
        total_chunks,
        title,
    } = request;

    let chunk_dir = state.chunks_dir.join(&upload_id);
    
    for i in 0..total_chunks {
        let chunk_path = chunk_dir.join(i.to_string());
        if !chunk_path.exists() {
            return Err(AppError::BadRequest(format!(
                "Missing chunk {} of {}",
                i, total_chunks
            )));
        }
    }

    let temp_output = state.data_dir.join(format!("merge_{}.tmp", upload_id));
    
    {
        let mut output_file = fs::File::create(&temp_output).await?;
        
        for i in 0..total_chunks {
            let chunk_path = chunk_dir.join(i.to_string());
            let chunk_data = fs::read(&chunk_path).await?;
            output_file.write_all(&chunk_data).await?;
        }
        
        output_file.flush().await?;
    }
    
    let metadata = fs::metadata(&temp_output).await?;
    let file_size = metadata.len() as i64;
    
    let mime_type = mime_guess::from_path(&filename)
        .first_or_octet_stream()
        .to_string();
    
    validate_video_file(&filename, &mime_type)?;
    
    let title = title.unwrap_or_else(|| {
        std::path::Path::new(&filename)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&filename)
            .to_string()
    });
    
    let video = create_video_internal(
        &state,
        &title,
        &filename,
        &temp_output,
        &mime_type,
        file_size,
    ).await?;
    
    let _ = fs::remove_file(&temp_output).await;
    let _ = fs::remove_dir_all(&chunk_dir).await;
    
    let response = VideoResponse::from(video);
    Ok((StatusCode::CREATED, axum::Json(response)))
}

async fn create_video_internal(
    state: &Arc<AppState>,
    title: &str,
    filename: &str,
    temp_path: &std::path::Path,
    mime_type: &str,
    file_size: i64,
) -> Result<Video, AppError> {
    let videos_dir = state.data_dir.join("videos");
    let thumbs_dir = state.data_dir.join("thumbs");
    
    fs::create_dir_all(&videos_dir).await?;
    fs::create_dir_all(&thumbs_dir).await?;
    
    let timestamp = chrono::Utc::now().timestamp_millis();
    let safe_filename = filename.replace('/', "_").replace('\\', "_");
    let storage_name = format!("{}_{}", timestamp, safe_filename);
    let storage_path = videos_dir.join(&storage_name);
    
    fs::rename(temp_path, &storage_path).await?;
    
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
