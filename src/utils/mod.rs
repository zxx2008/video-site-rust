pub mod ffmpeg;
pub mod validation;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

pub use validation::*;

/// Custom error type for application errors
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Bad request: {0}")]
    BadRequest(String),
    
    #[error("Internal error: {0}")]
    Internal(String),
    
    #[error("FFmpeg error: {0}")]
    FFmpeg(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::NotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::BadRequest(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::Database(_) | AppError::Io(_) | AppError::Internal(_) | AppError::FFmpeg(_) => {
                tracing::error!("Internal error: {}", self);
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            }
        };

        (status, message).into_response()
    }
}

/// Parse Range header for HTTP range requests
pub fn parse_range_header(range: &str, file_size: u64) -> Option<(u64, u64)> {
    let range = range.strip_prefix("bytes=")?;
    
    if let Some((start, end)) = range.split_once('-') {
        let start: u64 = start.parse().ok()?;
        let end: u64 = if end.is_empty() {
            file_size.saturating_sub(1)
        } else {
            end.parse().ok()?
        };
        
        if start <= end && end < file_size {
            return Some((start, end));
        }
    }
    
    None
}
