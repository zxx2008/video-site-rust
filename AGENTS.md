# AGENTS.md — VideoHub Rust Backend

## Project Overview

Rust/Axum backend API server for a video hosting platform. Replaces a Python/FastAPI implementation.
SQLite database via SQLx, async runtime via Tokio, video processing via FFmpeg CLI.

## Build / Run / Test Commands

```bash
cargo build                              # Debug build
cargo build --release                    # Release (LTO enabled, slow)
cargo run                                # Dev server on port 8000
DATA_DIR=/tmp/test-data RUST_LOG=debug cargo run  # With env overrides

cargo test                               # All tests
cargo test -- --nocapture                # Tests with stdout
cargo test test_sanitize_filename        # Single test by name
cargo test test_parse_range_header       # Single test by name
cargo test services::video::tests        # Tests in a module
cargo test utils::validation::tests      # Tests in a module

cargo clippy -- -D warnings              # Lint (no config — defaults)
cargo fmt -- --check                     # Format check
cargo fmt                                # Format apply
```

## Environment & Dependencies

| Variable   | Default                  | Description                            |
|------------|--------------------------|----------------------------------------|
| `DATA_DIR` | `/mnt/mydisk/video-site` | Root dir for videos/thumbs/chunks/db   |
| `PORT`     | `8000`                   | Server listen port                     |
| `RUST_LOG` | `info`                   | Log level (trace/debug/info/warn/error)|

**External dependency**: FFmpeg and ffprobe must be on PATH.
**Key crates**: axum 0.7, tokio 1.35, sqlx 0.7 (sqlite), serde 1.0, thiserror 1.0, anyhow 1.0, chrono 0.4, tracing 0.1.

## Architecture

```
src/
  main.rs           -- Entry point, router setup, AppState definition
  db/mod.rs          -- Database struct with SQLite pool, all SQL queries
  handlers/          -- HTTP request handlers (one file per endpoint group)
    mod.rs           -- Re-exports public handler functions
    video.rs         -- list_videos, get_video, delete_video
    upload.rs        -- upload_video (whole file via multipart)
    chunk.rs         -- upload_chunk (chunked upload)
    merge.rs         -- merge_chunks (assemble chunks into video)
    stream.rs        -- stream_video (HTTP Range support)
    download.rs      -- download_video (attachment disposition)
    thumb.rs         -- get_thumbnail
  models/mod.rs      -- All data structs (Video, VideoResponse, request types)
  services/video.rs  -- VideoService (business logic, partially used)
  utils/
    mod.rs           -- AppError enum, parse_range_header
    validation.rs    -- File type validation, sanitize_filename
    ffmpeg.rs        -- FFmpeg/ffprobe subprocess wrappers
  middleware/mod.rs   -- request_logger middleware (not wired in main.rs)
```

**Note**: `upload_video.rs`, `upload_chunk.rs`, `merge_chunks.rs` exist but are NOT referenced in
`handlers/mod.rs` — they are dead files duplicating `upload.rs`, `chunk.rs`, `merge.rs`.

## Shared State

`AppState` (defined in `main.rs`, import as `crate::AppState`) holds `Database`, `data_dir`,
`videos_dir`, `thumbs_dir`, `chunks_dir` — all `pub`. Shared via `Arc<AppState>`.
Handlers receive it as `State(state): State<Arc<AppState>>`.

## Code Style & Conventions

### Imports

Organize in this order, separated by blank lines:
1. External crate imports (`axum`, `tokio`, `serde`, etc.)
2. Standard library imports (`std::path::PathBuf`, `std::sync::Arc`)
3. Internal crate imports (`crate::models::*`, `crate::utils::*`)

- Group sub-imports from the same crate with braces
- Handlers typically glob-import models (`models::*`) and utils (`utils::*`)
- Database module uses explicit imports (`use crate::models::{Video, VideoMetadata}`)

### Error Handling

Custom `AppError` enum in `utils/mod.rs` using `thiserror` with variants:
`Database(sqlx::Error)`, `Io(std::io::Error)`, `NotFound(String)`, `BadRequest(String)`,
`Internal(String)`, `FFmpeg(String)`. Has `#[from]` for sqlx::Error and std::io::Error.

- Implements `IntoResponse` for Axum integration
- Handlers return `Result<impl IntoResponse, AppError>` or `Result<Response, AppError>`
- Use `?` operator with `#[from]` conversions for sqlx::Error, std::io::Error
- Construct manually for domain errors: `AppError::NotFound(format!(...))`
- `main()` returns `anyhow::Result<()>` (anyhow only at top level)
- Non-critical failures use `let _ = ...` to ignore (e.g., file cleanup)

### Handler Signatures

All handlers are async functions receiving `State(state): State<Arc<AppState>>` plus
extractors (`Path`, `Query`, `Json`, `Multipart`). Return `Result<impl IntoResponse, AppError>`.

- Return `(StatusCode, axum::Json(value))` tuples for JSON responses
- Return `Response` directly for binary/streaming responses (built via `Response::builder()`)
- Use `StatusCode::CREATED` for successful uploads, `StatusCode::OK` for reads

### Naming

- **Functions/variables**: `snake_case` — `upload_video`, `file_size`, `chunk_dir`
- **Types/structs**: `CamelCase` — `VideoResponse`, `AppError`, `MergeChunksRequest`
- **Constants**: `SCREAMING_SNAKE_CASE` — `ALLOWED_MIME_TYPES`, `ALLOWED_EXTENSIONS`
- **Modules**: `snake_case` file names — `merge_chunks.rs`, `upload_video.rs`
- Request structs: `*Request` suffix — `ListVideosRequest`, `MergeChunksRequest`
- Response structs: `*Response` suffix — `VideoResponse`, `ListVideosResponse`

### Struct Patterns

- Derive order: `Debug, Clone, Serialize, Deserialize` (and `sqlx::FromRow` for DB models)
- All struct fields are `pub`
- Use `#[serde(default)]` and `#[serde(default = "fn_name")]` for optional request fields
- Implement `From<DbModel>` for response types to convert DB rows to API responses

### Documentation

- `///` doc comments on all public functions, structs, and enums
- Brief single-line descriptions (not verbose)
- No inline `//` comments except for non-obvious logic

### String Handling

- Parameters: `&str` for borrowed strings, `&Path` for file paths
- Struct fields: owned `String` and `PathBuf`
- Conversion: `.to_string()` is preferred over `.into()`
- Path joining: `dir.join("subdir")` — never manual string concatenation for paths

### SQL

- Raw SQL strings with `r#"..."#` syntax
- Positional bind params: `?1`, `?2`, etc.
- Use `sqlx::query(...)` for writes, `sqlx::query_as::<_, Model>(...)` for reads
- `sqlx::query_scalar(...)` for single-value queries (e.g., COUNT)

### Async I/O

- Always use `tokio::fs` instead of `std::fs`
- Use `tokio::process::Command` for subprocesses (FFmpeg)
- Directories created with `tokio::fs::create_dir_all` before writing

### Tests

Tests use standard Rust conventions — `#[cfg(test)] mod tests` at bottom of file.
Use `#[test]` for sync tests, `#[tokio::test]` for async tests, `use super::*;` for imports.

Tests exist in: `services/video.rs`, `utils/validation.rs`, `utils/ffmpeg.rs`.
No integration tests directory. No test fixtures.

### Module Organization

- `mod.rs` files declare submodules and re-export public items
- Use `pub use` for flat public API: `pub use chunk::upload_chunk;`
- Glob re-export only for the main module: `pub use video::*;`

## Common Pitfalls

- No `rustfmt.toml` or `clippy.toml` — all defaults apply
- `AppState` is in `main.rs`, not a separate module — import as `crate::AppState`
- Dead files exist in `handlers/` (`upload_video.rs`, `upload_chunk.rs`, `merge_chunks.rs`) — ignore them
- `parse_range_header` is duplicated in both `utils/mod.rs` and `utils/validation.rs`
- `VideoService` in `services/video.rs` is partially implemented — handlers mostly bypass it and use `Database` directly
- Some error messages are in Chinese (e.g., `"删除成功"`, `"不支持的文件类型"`)
- The `middleware/mod.rs` defines `request_logger` but it is NOT wired into the router in `main.rs`
