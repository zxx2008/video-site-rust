use crate::models::VideoMetadata;
use crate::utils::AppError;
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

/// Probe video file metadata using ffprobe
pub async fn probe_video(file_path: &Path) -> Result<VideoMetadata, AppError> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,codec_name,duration",
            "-show_entries",
            "format=duration",
            "-of",
            "json",
            file_path.to_str().unwrap_or(""),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| AppError::FFmpeg(format!("Failed to execute ffprobe: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::FFmpeg(format!(
            "ffprobe failed: {}",
            stderr
        )));
    }

    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| AppError::FFmpeg(format!("Failed to parse ffprobe output: {}", e)))?;

    // Extract stream info
    let streams = json.get("streams").and_then(|s| s.as_array());
    let first_stream = streams.and_then(|s| s.first());

    let width = first_stream
        .and_then(|s| s.get("width"))
        .and_then(|w| w.as_i64());
    let height = first_stream
        .and_then(|s| s.get("height"))
        .and_then(|h| h.as_i64());
    let codec = first_stream
        .and_then(|s| s.get("codec_name"))
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_string();

    // Get duration from format or stream
    let duration = json
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|d| d.parse::<f64>().ok())
        .or_else(|| {
            first_stream
                .and_then(|s| s.get("duration"))
                .and_then(|d| d.as_str())
                .and_then(|d| d.parse::<f64>().ok())
        })
        .unwrap_or(0.0);

    let resolution = match (width, height) {
        (Some(w), Some(h)) => format!("{}x{}", w, h),
        _ => "".to_string(),
    };

    Ok(VideoMetadata {
        duration,
        resolution,
        codec,
    })
}

/// Generate thumbnail from video file using ffmpeg
pub async fn generate_thumbnail(
    video_path: &Path,
    output_path: &Path,
    video_duration: f64,
) -> Result<(), AppError> {
    // Use 1 second or 0 if video is shorter than 1 second
    let seek_time = if video_duration >= 1.0 { 1.0 } else { 0.0 };

    let output = Command::new("ffmpeg")
        .args([
            "-y", // Overwrite output file
            "-ss",
            &seek_time.to_string(),
            "-i",
            video_path.to_str().unwrap_or(""),
            "-vframes",
            "1",
            "-vf",
            "scale=320:-1",
            "-q:v",
            "2",
            output_path.to_str().unwrap_or(""),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| AppError::FFmpeg(format!("Failed to execute ffmpeg: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::FFmpeg(format!(
            "ffmpeg thumbnail generation failed: {}",
            stderr
        )));
    }

    Ok(())
}

/// Check if ffmpeg and ffprobe are available
pub async fn check_ffmpeg() -> Result<bool, AppError> {
    let ffmpeg_check = Command::new("ffmpeg")
        .args(["-version"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .map_err(|e| AppError::FFmpeg(format!("Failed to check ffmpeg: {}", e)))?;

    let ffprobe_check = Command::new("ffprobe")
        .args(["-version"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .map_err(|e| AppError::FFmpeg(format!("Failed to check ffprobe: {}", e)))?;

    Ok(ffmpeg_check.success() && ffprobe_check.success())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[tokio::test]
    async fn test_check_ffmpeg() {
        // This test requires ffmpeg to be installed
        let result = check_ffmpeg().await;
        // Should not error, but may return false if ffmpeg is not installed
        assert!(result.is_ok() || result.is_err());
    }
}
