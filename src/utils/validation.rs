use crate::utils::AppError;
use std::path::Path;

/// Allowed MIME types for video uploads
pub const ALLOWED_MIME_TYPES: &[&str] = &[
    "video/mp4",
    "video/x-matroska",
    "video/avi",
    "video/quicktime",
    "video/x-ms-wmv",
    "video/x-flv",
    "video/webm",
    "application/mp4", // Some systems report mp4 as this
];

/// Allowed file extensions for video uploads
pub const ALLOWED_EXTENSIONS: &[&str] = &["mp4", "mkv", "avi", "mov", "wmv", "flv", "webm"];

/// Validate video file type by MIME type and extension
pub fn validate_video_file(filename: &str, content_type: &str) -> Result<(), AppError> {
    // Check MIME type
    let mime_ok = ALLOWED_MIME_TYPES.iter().any(|&allowed| {
        content_type == allowed
            || content_type.starts_with(&format!("{}/", allowed.split('/').next().unwrap_or("")))
    });

    if !mime_ok {
        // Some browsers send generic mime types, so we'll be lenient for known extensions
        let extension_valid = check_extension(filename);
        if !extension_valid {
            return Err(AppError::BadRequest(format!(
                "不支持的文件类型: {} (MIME: {})",
                filename, content_type
            )));
        }
    }

    // Check file extension
    if !check_extension(filename) {
        return Err(AppError::BadRequest(format!(
            "不支持的文件扩展名: {}",
            filename
        )));
    }

    Ok(())
}

/// Check if file extension is allowed
fn check_extension(filename: &str) -> bool {
    let path = Path::new(filename);
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    ALLOWED_EXTENSIONS.contains(&extension.as_str())
}

/// Generate storage path for video file
pub fn generate_storage_path(data_dir: &Path, filename: &str) -> std::path::PathBuf {
    let timestamp = chrono::Utc::now().timestamp_millis();
    let safe_filename = sanitize_filename(filename);
    let storage_name = format!("{}_{}", timestamp, safe_filename);
    data_dir.join("videos").join(&storage_name)
}

/// Sanitize filename for safe storage
fn sanitize_filename(filename: &str) -> String {
    filename
        .replace('/', "_")
        .replace('\\', "_")
        .replace("..", "_")
}

/// Parse content range header
pub fn parse_range_header(range: &str, file_size: u64) -> Option<(u64, u64)> {
    // Range header format: "bytes=start-end" or "bytes=start-"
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_validate_video_file_valid() {
        // Valid MP4
        assert!(validate_video_file("test.mp4", "video/mp4").is_ok());

        // Valid MKV
        assert!(validate_video_file("test.mkv", "video/x-matroska").is_ok());

        // Valid AVI
        assert!(validate_video_file("test.avi", "video/avi").is_ok());
    }

    #[test]
    fn test_validate_video_file_invalid_mime() {
        // Invalid MIME type
        let result = validate_video_file("test.mp4", "image/jpeg");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_video_file_invalid_extension() {
        // Invalid extension
        let result = validate_video_file("test.txt", "video/mp4");
        assert!(result.is_err());
    }

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(sanitize_filename("test.mp4"), "test.mp4");
        assert_eq!(sanitize_filename("path/to/file.mp4"), "path_to_file.mp4");
        assert_eq!(sanitize_filename("file..name.mp4"), "file_name.mp4");
    }

    #[test]
    fn test_parse_range_header() {
        assert_eq!(parse_range_header("bytes=0-1023", 10000), Some((0, 1023)));
        assert_eq!(parse_range_header("bytes=500-", 10000), Some((500, 9999)));
        assert_eq!(parse_range_header("bytes=0-", 10000), Some((0, 9999)));
        assert_eq!(parse_range_header("invalid", 10000), None);
        assert_eq!(parse_range_header("bytes=0-20000", 10000), None); // end > file_size
    }
}
