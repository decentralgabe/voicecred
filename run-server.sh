#!/bin/bash

# VoiceCred Server Startup Script
# Ensures proper Python environment for PyO3 integration

set -e

echo "🚀 Starting VoiceCred Server with SpeechBrain Integration"
echo ""

kill -9 "$(lsof -t -i:8080)" 2>/dev/null || true

# Configure Python environment
# 1) Fully initialize pyenv
export PYENV_ROOT="$HOME/.pyenv"
export PATH="$PYENV_ROOT/bin:$PATH"
eval "$(pyenv init --path)"
eval "$(pyenv init -)"

# 2) Pin Pyo3 to the exact binary
export PYO3_PYTHON="$PYENV_ROOT/versions/3.12.8/bin/python3.12"
export RUSTFLAGS="-L $PYENV_ROOT/versions/3.12.8/lib -l python3.12"

# 3) Verify
echo "🐍 python3 -> $(which python3) $(python3 --version)"
echo "🐍 PYO3_PYTHON -> $PYO3_PYTHON $($PYO3_PYTHON --version)"
echo ""

# Build and run server
echo "🔨 Building VoiceCred server..."
cargo clean
cargo build --bin voicecred-server

echo ""
echo "🌐 Starting server on http://localhost:8080"
echo "🏥 Health check: http://localhost:8080/health"
echo "📋 API docs: http://localhost:8080/api/v1"
echo ""
echo "Press Ctrl+C to stop the server"
echo ""

exec cargo run --bin voicecred-server