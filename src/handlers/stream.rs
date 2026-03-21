use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::Response,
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

/// 最大内存缓冲区大小 - 超过此值使用流式传输 (1MB)
const MAX_MEMORY_BUFFER: u64 = 1024 * 1024;
/// 流式传输块大小 - 与Python保持一致 (1MB)
const STREAM_CHUNK_SIZE: usize = 1024 * 1024;

pub async fn stream_video(
	State(state): State<Arc<AppState>>,
	Path(id): Path<i64>,
	headers: axum::http::HeaderMap,
) -> Result<Response, AppError> {
	let video = state.db.get_video(id).await?;
	
	let video = match video {
		Some(v) => v,
		None => return Err(AppError::NotFound(format!("Video {} not found", id))),
	};
	
	// 优先使用 playback_path（转码后的播放副本）
	let (file_path, mime_type) = if let Some(ref playback) = video.playback_path {
		let pb = PathBuf::from(playback);
		if pb.exists() {
			(pb, "video/mp4".to_string())
		} else {
			(PathBuf::from(&video.storage_path), video.mime_type.clone())
		}
	} else {
		(PathBuf::from(&video.storage_path), video.mime_type.clone())
	};
	
	if !file_path.exists() {
		return Err(AppError::NotFound("Video file not found".to_string()));
	}
    
    let metadata = fs::metadata(&file_path).await?;
    let file_size = metadata.len();
    
    let range_header = headers.get(header::RANGE).and_then(|h| h.to_str().ok());
    
    // 处理 Range 请求
    if let Some(range) = range_header {
        if let Some((start, end)) = parse_range_header(range, file_size) {
            let content_length = end - start + 1;
            
            // 对于小范围请求，直接读取到内存
            if content_length <= MAX_MEMORY_BUFFER {
                let mut file = fs::File::open(&file_path).await?;
                file.seek(std::io::SeekFrom::Start(start)).await?;
                
                let mut buffer = vec![0u8; content_length as usize];
                file.read_exact(&mut buffer).await?;
                
                return Ok(Response::builder()
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header(header::CONTENT_TYPE, &mime_type)
                    .header(header::CONTENT_LENGTH, content_length)
                    .header(header::CONTENT_RANGE, format!("bytes {}-{}/{}", start, end, file_size))
                    .header(header::ACCEPT_RANGES, "bytes")
                    .body(Body::from(buffer))
                    .map_err(|e| AppError::Internal(e.to_string()))?);
            }
            
            // 大范围使用流式传输 - 使用与Python相同的1MB块大小
            let (tx, rx) = tokio::sync::mpsc::channel::<Result<axum::body::Bytes, std::io::Error>>(4);
            
            let file_path_clone = file_path.clone();
            
            tokio::spawn(async move {
                let mut file = match fs::File::open(&file_path_clone).await {
                    Ok(f) => f,
                    Err(_) => return,
                };
                
                if file.seek(std::io::SeekFrom::Start(start)).await.is_err() {
                    return;
                }
                
                let mut remaining = content_length;
                let mut buffer = vec![0u8; STREAM_CHUNK_SIZE]; // 1MB buffer
                
                while remaining > 0 {
                    let to_read = std::cmp::min(buffer.len() as u64, remaining) as usize;
                    match file.read_exact(&mut buffer[..to_read]).await {
                        Ok(_) => {
                            let chunk = axum::body::Bytes::copy_from_slice(&buffer[..to_read]);
                            if tx.send(Ok(chunk)).await.is_err() {
                                break;
                            }
                            remaining -= to_read as u64;
                        }
                        Err(_) => break,
                    }
                }
            });
            
            let stream = tokio_stream::wrappers::ReceiverStream::new(rx);
            let body = Body::from_stream(stream);
            
            return Ok(Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, &mime_type)
                .header(header::CONTENT_LENGTH, content_length)
                .header(header::CONTENT_RANGE, format!("bytes {}-{}/{}", start, end, file_size))
                .header(header::ACCEPT_RANGES, "bytes")
                .body(body)
                .map_err(|e| AppError::Internal(e.to_string()))?);
        }
    }
    
    // 非 Range 请求 - 小文件直接加载，大文件使用流式传输
    if file_size <= MAX_MEMORY_BUFFER {
        // 小文件直接读取到内存
        let file_content = fs::read(&file_path).await?;
        
        let response = Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, &mime_type)
            .header(header::CONTENT_LENGTH, file_size)
            .header(header::ACCEPT_RANGES, "bytes")
            .body(Body::from(file_content))
            .map_err(|e| AppError::Internal(e.to_string()))?;
        
        return Ok(response);
    }
    
    // 大文件使用流式传输 - 使用与Python相同的1MB块大小
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<axum::body::Bytes, std::io::Error>>(4);
    
    let file_path_clone = file_path.clone();
    
    tokio::spawn(async move {
        let mut file = match fs::File::open(&file_path_clone).await {
            Ok(f) => f,
            Err(_) => return,
        };
        
        let mut buffer = vec![0u8; STREAM_CHUNK_SIZE]; // 1MB buffer
        
        loop {
            match file.read(&mut buffer).await {
                Ok(0) => break,
                Ok(n) => {
                    let chunk = axum::body::Bytes::copy_from_slice(&buffer[..n]);
                    if tx.send(Ok(chunk)).await.is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
    
    let stream = tokio_stream::wrappers::ReceiverStream::new(rx);
    let body = Body::from_stream(stream);
    
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, &mime_type)
        .header(header::CONTENT_LENGTH, file_size)
        .header(header::ACCEPT_RANGES, "bytes")
        .body(body)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    
    Ok(response)
}
