use axum::{
    extract::{multipart::Multipart, State},
    http::StatusCode,
    response::IntoResponse,
};
use std::sync::Arc;
use tokio::fs;

use crate::{
    utils::AppError,
    AppState,
};

pub async fn upload_chunk(
    State(state): State<Arc<AppState>>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut upload_id = None;
    let mut chunk_index: Option<i32> = None;
    let mut file_data: Option<Vec<u8>> = None;

    while let Some(mut field) = multipart.next_field().await.map_err(|e| {
        AppError::BadRequest(format!("Failed to read multipart field: {}", e))
    })? {
        let name = field.name().map(|n| n.to_string());

        match name.as_deref() {
            Some("uploadId") => {
                upload_id = Some(field.text().await.map_err(|e| {
                    AppError::BadRequest(format!("Failed to read uploadId: {}", e))
                })?);
            }
            Some("chunkIndex") => {
                let value = field.text().await.map_err(|e| {
                    AppError::BadRequest(format!("Failed to read chunkIndex: {}", e))
                })?;
                chunk_index = value.parse::<i32>().ok();
            }
            Some("file") => {
                let mut data = Vec::new();
                while let Some(chunk) = field.chunk().await.map_err(|e| {
                    AppError::BadRequest(format!("Failed to read file chunk: {}", e))
                })? {
                    data.extend_from_slice(&chunk);
                }
                file_data = Some(data);
            }
            _ => {}
        }
    }

    let upload_id = upload_id.ok_or_else(|| {
        AppError::BadRequest("Missing uploadId".to_string())
    })?;
    
    let chunk_index = chunk_index.ok_or_else(|| {
        AppError::BadRequest("Missing chunkIndex".to_string())
    })?;
    
    let file_data = file_data.ok_or_else(|| {
        AppError::BadRequest("Missing file data".to_string())
    })?;

    let chunk_dir = state.chunks_dir.join(&upload_id);
    fs::create_dir_all(&chunk_dir).await?;
    
    let chunk_path = chunk_dir.join(chunk_index.to_string());
    fs::write(&chunk_path, &file_data).await?;

    let response = serde_json::json!({
        "chunkIndex": chunk_index,
        "uploaded": true
    });

    Ok((StatusCode::OK, axum::Json(response)))
}
