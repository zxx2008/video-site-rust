#!/bin/bash

# VideoHub Backend Build Script

set -e

echo "Building VideoHub Backend (Rust)..."

# Check if cargo is installed
if ! command -v cargo &> /dev/null; then
    echo "Error: cargo is not installed. Please install Rust first."
    exit 1
fi

# Install sqlx-cli if not present
if ! command -v sqlx &> /dev/null; then
    echo "Installing sqlx-cli..."
    cargo install sqlx-cli --features sqlite
fi

# Build the project
echo "Building release binary..."
cargo build --release

echo "Build complete!"
echo "Binary location: target/release/videohub-backend"
echo ""
echo "To run the server:"
echo "  ./target/release/videohub-backend"
echo ""
echo "Or with custom data directory:"
echo "  DATA_DIR=/path/to/data ./target/release/videohub-backend"
