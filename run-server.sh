#!/bin/bash

# VoiceCred Server Startup Script
# Ensures proper Python environment for PyO3 integration

set -e

echo "🚀 Starting VoiceCred Server with SpeechBrain Integration"
echo ""

# Configure Python environment
export PATH="$(pyenv root)/shims:$PATH"
export PYO3_PYTHON="$(pyenv which python3)"
export RUSTFLAGS="-L /Users/gabe.cohen/.pyenv/versions/3.12.8/lib -l python3.12"

# Verify Python version
echo "🐍 Python version: $(python3 --version)"
echo "📍 Python path: $(which python3)"
echo ""

# Build and run server
echo "🔨 Building VoiceCred server..."
cargo build --bin voicecred-server

echo ""
echo "🌐 Starting server on http://localhost:8080"
echo "🏥 Health check: http://localhost:8080/health"
echo "📋 API docs: http://localhost:8080/api/v1"
echo ""
echo "Press Ctrl+C to stop the server"
echo ""

exec cargo run --bin voicecred-server