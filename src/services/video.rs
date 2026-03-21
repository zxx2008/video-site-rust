use crate::db::Database;
use crate::models::{Video, VideoMetadata};
use crate::utils::{ffmpeg, AppError};
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::io::AsyncWriteExt;

/// Service for handling video operations
pub struct VideoService {
    db: Database,
    data_dir: PathBuf,
}

impl VideoService {
    /// Create a new video service
    pub fn new(db: Database, data_dir: PathBuf) -> Self {
        Self { db, data_dir }
    }

    /// Get videos directory path
    fn videos_dir(&self) -> PathBuf {
        self.data_dir.join("videos")
    }

    /// Get thumbnails directory path
    fn thumbs_dir(&self) -> PathBuf {
        self.data_dir.join("thumbs")
    }

    /// Get chunks directory path
    fn chunks_dir(&self) -> PathBuf {
        self.data_dir.join("chunks")
    }

    /// Generate storage path for a new video
    fn generate_storage_path(&self, filename: &str) -> PathBuf {
        let timestamp = chrono::Utc::now().timestamp_millis();
        let safe_filename = sanitize_filename(filename);
        let storage_name = format!("{}_{}", timestamp, safe_filename);
        self.videos_dir().join(&storage_name)
    }

    /// Save upload chunk
    pub async fn save_chunk(
        &self,
        upload_id: &str,
        chunk_index: i32,
        data: &[u8],
    ) -> Result<(), AppError> {
        let chunk_dir = self.chunks_dir().join(upload_id);
        fs::create_dir_all(&chunk_dir).await?;
        
        let chunk_path = chunk_dir.join(chunk_index.to_string());
        fs::write(&chunk_path, data).await?;

        Ok(())
    }

    /// Merge chunks into a single file
    pub async fn merge_chunks(
        &self,
        upload_id: &str,
        total_chunks: i32,
        output_path: &Path,
    ) -> Result<(), AppError> {
        let chunk_dir = self.chunks_dir().join(upload_id);

        // Ensure output directory exists
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        // Create output file
        let mut output = fs::File::create(output_path).await?;

        // Merge chunks in order
        for i in 0..total_chunks {
            let chunk_path = chunk_dir.join(i.to_string());
            let chunk_data = fs::read(&chunk_path).await?;
            output.write_all(&chunk_data).await?;
        }

        // Clean up chunks
        let _ = fs::remove_dir_all(&chunk_dir).await;

        Ok(())
    }

    /// Clean up chunks for an upload
    pub async fn cleanup_chunks(&self, upload_id: &str) -> Result<(), AppError> {
        let chunk_dir = self.chunks_dir().join(upload_id);
        if chunk_dir.exists() {
            fs::remove_dir_all(&chunk_dir).await?;
        }
        Ok(())
    }
}

/// Sanitize filename for safe storage
fn sanitize_filename(filename: &str) -> String {
    filename
        .replace('/', "_")
        .replace('\\', "_")
        .replace("..", "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(sanitize_filename("test.mp4"), "test.mp4");
        assert_eq!(sanitize_filename("path/to/file.mp4"), "path_to_file.mp4");
        assert_eq!(sanitize_filename("file..name.mp4"), "file_name.mp4");
    }
}
