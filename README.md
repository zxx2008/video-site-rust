# VideoHub Backend (Rust)

Rust implementation of the VideoHub backend API server, replacing the original Python/FastAPI implementation.

## Features

- **High Performance**: Built with Rust and Axum for maximum performance
- **Async I/O**: Full async/await support with Tokio runtime
- **Video Streaming**: HTTP Range request support for video streaming
- **Chunked Upload**: Support for large file uploads via chunked transfer
- **FFmpeg Integration**: Automatic video metadata extraction and thumbnail generation
- **SQLite Database**: Lightweight, file-based database with SQLx

## API Endpoints

### Health
- `GET /api/health` - Health check

### Videos
- `GET /api/videos` - List videos with pagination
- `POST /api/videos/upload` - Upload video (whole file)
- `POST /api/videos/upload/chunk` - Upload chunk
- `POST /api/videos/upload/merge` - Merge chunks
- `GET /api/videos/:id` - Get video details
- `DELETE /api/videos/:id` - Delete video
- `GET /api/videos/:id/stream` - Stream video (with Range support)
- `GET /api/videos/:id/download` - Download video
- `GET /api/videos/:id/thumbnail` - Get thumbnail

## Project Structure

```
video-site-rust/
├── Cargo.toml          # Rust dependencies
├── src/
│   ├── main.rs         # Application entry point
│   ├── db/             # Database module
│   ├── handlers/       # HTTP request handlers
│   ├── middleware/     # Axum middleware
│   ├── models/         # Data models
│   ├── services/       # Business logic
│   └── utils/          # Utility functions
├── scripts/            # Build and run scripts
└── README.md
```

## Prerequisites

- Rust 1.75+ with Cargo
- FFmpeg and ffprobe installed
- SQLite (usually included with Rust sqlx)

### Install FFmpeg

**Ubuntu/Debian:**
```bash
sudo apt update
sudo apt install ffmpeg
```

**macOS:**
```bash
brew install ffmpeg
```

**CentOS/RHEL:**
```bash
sudo yum install ffmpeg
```

## Installation

1. Clone the repository:
```bash
cd /home/zxx/video-site-rust
```

2. Build the project:
```bash
cargo build --release
```

## Configuration

Environment variables:

| Variable | Description | Default |
|----------|-------------|---------|
| `DATA_DIR` | Directory for videos, thumbnails, and database | `/mnt/mydisk/video-site` |
| `PORT` | Server port | `8000` |
| `RUST_LOG` | Log level (trace, debug, info, warn, error) | `info` |

## Running

### Development Mode

```bash
# With default settings
cargo run

# With custom data directory
DATA_DIR=/path/to/data cargo run

# With debug logging
RUST_LOG=debug cargo run
```

### Production Mode

```bash
# Build release binary
cargo build --release

# Run binary
./target/release/videohub-backend

# Or with environment variables
DATA_DIR=/mnt/data PORT=8000 ./target/release/videohub-backend
```

### Using Scripts

```bash
# Development mode with auto-reload
./scripts/run-dev.sh

# Build production binary
./scripts/build.sh
```

## API Documentation

Once the server is running, API documentation is available at:

- Swagger UI: http://localhost:8000/docs (if implemented)
- Or use the endpoints directly as documented above

## Testing

Run tests with:

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

## Performance

The Rust implementation provides significant performance improvements over the Python version:

- **Lower latency**: Rust's zero-cost abstractions and async runtime reduce request latency
- **Higher throughput**: Better CPU utilization and memory efficiency
- **Lower memory usage**: No Python interpreter overhead or GIL constraints
- **Better concurrency**: True parallelism with Tokio's work-stealing scheduler

## Troubleshooting

### FFmpeg not found

Ensure FFmpeg is installed and available in PATH:
```bash
which ffmpeg
which ffprobe
```

### Permission denied on data directory

Ensure the data directory is writable:
```bash
chmod 755 /path/to/data
chown $USER:$USER /path/to/data
```

### Database locked

SQLite doesn't handle concurrent writes well. If you see "database is locked" errors:
- Ensure only one instance is running
- Check for stuck processes: `ps aux | grep videohub`
- Delete lock file: `rm /path/to/data/videohub.db-journal`

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is part of VideoHub. See the main project for license information.

## Acknowledgments

- Built with [Axum](https://github.com/tokio-rs/axum) - Ergonomic and modular web framework
- Database access via [SQLx](https://github.com/launchbadge/sqlx) - Async SQL for Rust
- Async runtime powered by [Tokio](https://tokio.rs/) - Rust async runtime
- Video processing with [FFmpeg](https://ffmpeg.org/) - Complete solution for video processing
