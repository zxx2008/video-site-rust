use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Video record from database
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Video {
    pub id: i64,
    pub title: String,
    pub filename: String,
    pub storage_path: String,
    pub playback_path: Option<String>,
    pub thumbnail_path: Option<String>,
    pub mime_type: String,
    pub file_size: i64,
    pub duration: f64,
    pub resolution: String,
    pub codec: String,
    pub created_at: DateTime<Utc>,
}

/// Video metadata extracted from video file
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VideoMetadata {
    pub duration: f64,
    pub resolution: String,
    pub codec: String,
}

/// Request for listing videos
#[derive(Debug, Clone, Deserialize)]
pub struct ListVideosRequest {
    #[serde(default = "default_page")]
    pub page: i32,
    #[serde(default = "default_page_size")]
    pub page_size: i32,
}

fn default_page() -> i32 {
    1
}

fn default_page_size() -> i32 {
    20
}

/// Response for video list
#[derive(Debug, Clone, Serialize)]
pub struct ListVideosResponse {
    pub items: Vec<VideoResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

/// Video response for API (with computed fields)
#[derive(Debug, Clone, Serialize)]
pub struct VideoResponse {
    pub id: i64,
    pub title: String,
    pub filename: String,
    pub mime_type: String,
    pub file_size: i64,
    pub duration: f64,
    pub resolution: String,
    pub codec: String,
    pub thumbnail_path: String,
    pub created_at: DateTime<Utc>,
}

impl From<Video> for VideoResponse {
    fn from(video: Video) -> Self {
        Self {
            id: video.id,
            title: video.title,
            filename: video.filename,
            mime_type: video.mime_type,
            file_size: video.file_size,
            duration: video.duration,
            resolution: video.resolution,
            codec: video.codec,
            thumbnail_path: format!("/api/videos/{}/thumbnail", video.id),
            created_at: video.created_at,
        }
    }
}

/// Request for merging chunks
#[derive(Debug, Clone, Deserialize)]
pub struct MergeChunksRequest {
    pub upload_id: String,
    pub filename: String,
    pub total_chunks: i32,
    #[serde(default)]
    pub title: Option<String>,
}

/// Request for video upload (title only, file is multipart)
#[derive(Debug, Clone, Deserialize)]
pub struct UploadVideoRequest {
    #[serde(default)]
    pub title: Option<String>,
}
