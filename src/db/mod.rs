use anyhow::Result;
use sqlx::{sqlite::{SqliteConnectOptions, SqlitePoolOptions}, Pool, Sqlite};
use std::path::Path;
use std::str::FromStr;

use crate::models::{Video, VideoMetadata};

/// Database connection pool
#[derive(Clone)]
pub struct Database {
    pool: Pool<Sqlite>,
}

impl Database {
    /// Create a new database connection
    pub async fn new(db_path: &Path) -> Result<Self> {
        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        // Create connection pool
        let database_url = format!("sqlite:{}", db_path.display());
        let options = SqliteConnectOptions::from_str(&database_url)?
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;

        // Initialize schema
        Self::init_schema(&pool).await?;

        Ok(Self { pool })
    }

    /// Initialize database schema
    async fn init_schema(pool: &Pool<Sqlite>) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS videos (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                filename TEXT NOT NULL,
                storage_path TEXT NOT NULL,
                playback_path TEXT DEFAULT NULL,
                thumbnail_path TEXT DEFAULT NULL,
                mime_type TEXT NOT NULL,
                file_size INTEGER NOT NULL,
                duration REAL DEFAULT 0,
                resolution TEXT DEFAULT '',
                sample_aspect_ratio TEXT DEFAULT '',
                display_aspect_ratio TEXT DEFAULT '',
                rotation INTEGER DEFAULT 0,
                display_width INTEGER DEFAULT 0,
                display_height INTEGER DEFAULT 0,
                final_display_aspect_ratio TEXT DEFAULT '',
                codec TEXT DEFAULT '',
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_videos_created_at ON videos(created_at DESC);
            "#,
        )
        .execute(pool)
        .await?;

        Ok(())
    }

    /// Create a new video record
    pub async fn create_video(
        &self,
        title: &str,
        filename: &str,
        storage_path: &str,
        mime_type: &str,
        file_size: i64,
        metadata: &VideoMetadata,
    ) -> Result<i64, sqlx::Error> {
        let result = sqlx::query(
            r#"
            INSERT INTO videos (title, filename, storage_path, mime_type, file_size, duration, resolution, codec)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
        )
        .bind(title)
        .bind(filename)
        .bind(storage_path)
        .bind(mime_type)
        .bind(file_size)
        .bind(metadata.duration)
        .bind(&metadata.resolution)
        .bind(&metadata.codec)
        .execute(&self.pool)
        .await?;

        Ok(result.last_insert_rowid())
    }

    /// Update video thumbnail path
    pub async fn update_thumbnail(&self, video_id: i64, thumbnail_path: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            UPDATE videos SET thumbnail_path = ?1 WHERE id = ?2
            "#,
        )
        .bind(thumbnail_path)
        .bind(video_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Get video by ID
    pub async fn get_video(&self, video_id: i64) -> Result<Option<Video>, sqlx::Error> {
        let video = sqlx::query_as::<_, Video>(
            r#"
            SELECT * FROM videos WHERE id = ?1
            "#,
        )
        .bind(video_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(video)
    }

    /// List videos with pagination
    pub async fn list_videos(&self, page: i32, page_size: i32) -> Result<(Vec<Video>, i64), sqlx::Error> {
        let offset = (page - 1) * page_size;

        // Get total count
        let total: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*) FROM videos
            "#,
        )
        .fetch_one(&self.pool)
        .await?;

        // Get videos for current page
        let videos = sqlx::query_as::<_, Video>(
            r#"
            SELECT * FROM videos
            ORDER BY created_at DESC
            LIMIT ?1 OFFSET ?2
            "#,
        )
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok((videos, total))
    }

    /// Delete video by ID
    pub async fn delete_video(&self, video_id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM videos WHERE id = ?1
            "#,
        )
        .bind(video_id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
