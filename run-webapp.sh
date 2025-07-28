#!/bin/bash

# VoiceCred Demo WebApp Startup Script

set -e

echo "🎤 Starting VoiceCred Demo WebApp"
echo ""

cd demo-webapp

# Check if node_modules exists
if [ ! -d "node_modules" ]; then
    echo "📦 Installing dependencies..."
    npm install
    echo ""
fi

echo "🌐 Starting development server on http://localhost:3000"
echo "🔗 API proxy configured for http://localhost:8080"
echo ""
echo "Features available:"
echo "  • Voice registration with real SpeechBrain neural networks"
echo "  • Real-time audio recording and waveform visualization"
echo "  • JWT credential management with EdDSA signatures"
echo "  • Model status monitoring and health indicators"
echo ""
echo "Press Ctrl+C to stop the server"
echo ""

exec npm run dev