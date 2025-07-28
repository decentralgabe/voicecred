# VoiceCred Demo WebApp

A modern React demonstration of the VoiceCred voice biometric authentication system powered by SpeechBrain ECAPA-TDNN neural networks.

## Features

### 🎤 Voice Registration
- Generate cryptographically secure challenge text
- Real-time audio recording with waveform visualization
- Neural network voice embedding extraction (192-dimensional)
- JWT credential issuance with EdDSA signatures

### ✅ Voice Verification  
- Select from registered voice credentials
- Challenge-response verification workflow
- Real-time confidence scoring and similarity metrics
- Detailed neural network analysis results

### 🧠 Real-time Model Status
- SpeechBrain ECAPA-TDNN model health monitoring
- Live neural network status indicators
- PyO3 integration status display

### 📊 Advanced Metrics
- Voice similarity heatmaps
- Confidence score trends
- Audio quality assessment
- Processing time analytics

## Technology Stack

- **Frontend**: React 19 + TypeScript + Vite
- **Styling**: Tailwind CSS with custom voice themes
- **Audio**: Web Audio API with MediaRecorder
- **Icons**: Lucide React
- **Backend**: VoiceCred Rust API with SpeechBrain integration

## Quick Start

### Prerequisites

1. **VoiceCred API Server Running**:
   ```bash
   # From project root
   cargo run --bin voicecred-server
   # Server starts at http://localhost:8080
   ```

2. **Python 3.12.8** with SpeechBrain models working

### Development

```bash
# Install dependencies
npm install

# Start development server
npm run dev

# Open http://localhost:3000
```

### Production Build

```bash
# Build for production
npm run build

# Preview production build
npm run preview
```

## Usage Flow

### 1. Landing Page
- View SpeechBrain model status
- Choose between voice registration or verification
- See system capabilities and features

### 2. Voice Registration
1. Click "Start Registration" 
2. System generates phonetically diverse challenge text
3. Click microphone to record voice reading the challenge
4. Real-time waveform visualization during recording
5. Neural network processes audio and extracts 192D embedding
6. Receive signed JWT credential with voice template

### 3. Voice Verification
1. Select registered voice credential
2. System generates new verification challenge
3. Record voice reading new challenge text
4. Neural network compares embeddings using cosine similarity
5. View detailed results:
   - Verification success/failure
   - Confidence percentage
   - Similarity score vs threshold
   - Audio quality metrics
   - Processing time

### 4. Analytics Dashboard
- View verification history and trends
- Analyze confidence scores over time  
- Compare voice similarity patterns
- Monitor audio quality metrics

## API Integration

The webapp communicates with the VoiceCred Rust API:

```typescript
// Challenge generation
POST /api/v1/challenges/generate

// Credential issuance  
POST /api/v1/credentials/issue
Content-Type: multipart/form-data
- audio: File (WAV format)
- challenge_id: string

// Voice verification
POST /api/v1/credentials/verify  
Content-Type: multipart/form-data
- audio: File (WAV format)
- credential: string (JWT token)
- challenge_id: string

// Model health check
GET /api/v1/health
```

## Audio Processing

### Recording Configuration
- **Sample Rate**: 16kHz (SpeechBrain requirement)
- **Channels**: Mono (1 channel)
- **Bit Depth**: 16-bit PCM
- **Format**: WAV (converted from WebM/MP4)
- **Duration**: 3-30 seconds

### Real-time Features
- Live waveform visualization
- Audio level monitoring
- Quality assessment
- Duration tracking with auto-stop

## Security Features

### Voice Templates
- Non-reversible ECAPA-TDNN embeddings
- Cannot reconstruct original audio
- 192-dimensional neural network features
- Base64 encoded in JWT tokens

### Credentials
- EdDSA (Ed25519) digital signatures
- Time-limited validity (expiration)
- Challenge-response authentication
- Cryptographically secure challenge generation

### Privacy
- No raw audio storage
- Local audio processing
- Secure credential management
- GDPR-compliant biometric handling

## Development Notes

### Project Structure
```
src/
├── components/          # React components
│   ├── VoiceRecorder.tsx       # Audio recording UI
│   ├── ChallengeDisplay.tsx    # Challenge text display
│   ├── CredentialCard.tsx      # JWT credential management
│   └── ModelStatus.tsx         # SpeechBrain status indicator
├── services/           # API and audio services
│   ├── api.ts                  # Backend communication  
│   └── audio.ts                # Web Audio API integration
├── hooks/              # Custom React hooks
│   └── useAudioRecorder.ts     # Audio recording logic
├── types/              # TypeScript definitions
│   ├── api.ts                  # API response types
│   └── app.ts                  # Application types
└── App.tsx             # Main application component
```

### Responsive Design
- Mobile-first responsive layout
- Touch-friendly recording controls
- Adaptive audio visualization
- Dark mode support

### Error Handling
- Microphone permission management
- Network error recovery
- Audio format validation
- Neural network failure handling

## Demo Scenarios

### Basic Voice Authentication
1. Register your voice with a challenge
2. Verify using the same voice → High confidence (>90%)
3. Try verification with different person → Low confidence (<50%)

### Voice Similarity Testing
1. Register multiple voice samples
2. Test verification across different recordings
3. Analyze confidence trends and similarity patterns
4. Compare audio quality impact on accuracy

### Model Performance Analysis
1. Monitor SpeechBrain model loading
2. Test neural network processing times  
3. Analyze embedding extraction performance
4. Validate 192-dimensional feature consistency

## Troubleshooting

### Common Issues

**"Microphone permission denied"**
- Check browser microphone permissions
- Ensure HTTPS or localhost access
- Try different browser if needed

**"Model not loaded"**  
- Verify VoiceCred API server is running
- Check Python 3.12.8 and SpeechBrain installation
- Review server logs for PyO3 errors

**"Recording failed"**
- Check audio format support
- Verify Web Audio API compatibility
- Try different microphone/audio device

**"Verification always fails"**
- Ensure using same voice for registration and verification
- Check audio quality and duration (3+ seconds)
- Verify challenge text is read correctly

### Browser Compatibility

- **Chrome/Edge**: Full support ✅
- **Firefox**: Full support ✅  
- **Safari**: Limited WebM support (MP4 fallback) ⚠️
- **Mobile browsers**: Basic support ✅

## Contributing

1. Follow React/TypeScript best practices
2. Use Tailwind CSS for styling
3. Maintain responsive design principles
4. Add proper error handling
5. Update types when changing APIs
6. Test audio functionality across browsers

## License

MIT License - See main project LICENSE file.