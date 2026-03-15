#!/bin/bash

# VideoHub Backend Development Run Script

set -e

echo "Starting VideoHub Backend in development mode..."

# Check if cargo is installed
if ! command -v cargo &> /dev/null; then
    echo "Error: cargo is not installed. Please install Rust first."
    exit 1
fi

# Set default data directory if not set
if [ -z "$DATA_DIR" ]; then
    export DATA_DIR="/mnt/mydisk/video-site"
    echo "Using default DATA_DIR: $DATA_DIR"
fi

# Set default log level
if [ -z "$RUST_LOG" ]; then
    export RUST_LOG="info"
fi

# Create data directories if they don't exist
mkdir -p "$DATA_DIR"/videos
mkdir -p "$DATA_DIR"/thumbs
mkdir -p "$DATA_DIR"/chunks

echo ""
echo "Configuration:"
echo "  DATA_DIR: $DATA_DIR"
echo "  RUST_LOG: $RUST_LOG"
echo "  Server: http://localhost:8000"
echo ""
echo "Press Ctrl+C to stop"
echo ""

# Run with cargo watch if available, otherwise regular run
if command -v cargo-watch &> /dev/null; then
    cargo watch -x run
else
    cargo run
fi
