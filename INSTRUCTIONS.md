# INSTRUCTIONS.md

## Project Objective

Build a voice credentials system that extends World ID's proof-of-personhood with voice biometric verification. The system enables secure voice-based authentication through verifiable credentials containing voice embeddings.

## Core Requirements

### 1. Voice Credential Issuance

**Flow:**
1. Credential issuer generates challenge text with sufficient entropy for voice differentiation
2. User records audio sample reading the challenge text 
3. System validates the text was read correctly and extracts unique voice signature
4. Voice embedding is created using SpeechBrain ECAPA-TDNN model
5. Signed credential is issued containing the voice embedding
6. User receives verifiable credential

**Technical Requirements:**
- Audio validation: Minimum 30 seconds, clear speech, proper format (WAV/MP3)
- Text verification: Ensure user read the exact challenge text
- Voice embedding: 192-dimensional ECAPA-TDNN embedding vector
- Credential format: JWT with embedded voice template and issuer signature
- Security: No raw audio storage, only non-reversible embeddings

### 2. Voice Challenge Verification

**Flow:**
1. Relying party challenges user with random sentence/paragraph
2. User submits audio recording + existing voice credential
3. System extracts voice embedding from new audio sample
4. Voice matching performed against credential's embedded template
5. Verification result returned with confidence score

**Technical Requirements:**
- Challenge generation: Random text with phonetic diversity
- Voice matching: Cosine similarity between embeddings
- Threshold: Configurable similarity threshold (default: 0.75)
- Response: JSON with verification status, confidence score, and metadata
- Performance: Sub-2 second verification time

## API Specifications

### Issuance Endpoint

```
POST /api/v1/credentials/issue
Content-Type: multipart/form-data

Parameters:
- audio: Audio file (WAV/MP3, max 10MB)
- challenge_id: UUID of the challenge text
- user_id: Optional user identifier

Response:
{
  "credential": "eyJhbGciOiJFZERTQSIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJpc3N1ZXItaWQiLCJzdWIiOiJ1c2VyLWlkIiwiZXhwIjoxNzA3MjY0MDAwLCJpYXQiOjE2NDA5OTUyMDAsImp0aSI6ImNyZWQtaWQiLCJ2b2ljZV90ZW1wbGF0ZSI6ImJhc2U2NC1lbmNvZGVkLWVtYmVkZGluZyIsImNoYWxsZW5nZV9pZCI6InV1aWQiLCJjb25maWRlbmNlIjowLjk1LCJ0ZW1wbGF0ZV92ZXJzaW9uIjoidjEuMCIsImNyZWRlbnRpYWxfdHlwZSI6IlZvaWNlQ3JlZGVudGlhbCJ9.signature",
  "metadata": {
    "processingTime": "1.2s",
    "audioQuality": "high",
    "templateVersion": "v1.0"
  }
}
```

### Challenge Generation Endpoint

```
POST /api/v1/challenges/generate

Response:
{
  "challenge": {
    "id": "uuid",
    "text": "The quick brown fox jumps over the lazy dog...",
    "expiresAt": "2025-01-01T01:00:00Z",
    "entropy": 256,
    "language": "en"
  }
}
```

### Verification Endpoint

```
POST /api/v1/credentials/verify
Content-Type: multipart/form-data

Parameters:
- audio: Audio file (WAV/MP3, max 10MB)
- credential: JWT credential token
- challenge_id: UUID of the challenge used

Response:
{
  "verified": true,
  "confidence": 0.87,
  "details": {
    "voiceMatch": true,
    "credentialValid": true,
    "challengeValid": true,
    "processingTime": "0.8s"
  },
  "metadata": {
    "similarityScore": 0.87,
    "threshold": 0.75,
    "audioQuality": "medium"
  }
}
```

## Security Requirements

### Voice Template Security
- Use non-reversible ECAPA-TDNN embeddings
- No storage of raw audio files
- Secure deletion of temporary processing files
- Template encryption at rest

### Anti-Spoofing Measures
- Implement liveness detection for audio samples
- Detect presentation attacks (playback, synthetic speech)
- Validate audio quality and naturalness
- Rate limiting on verification attempts

### Privacy Protection
- Local voice processing where possible
- Minimal data collection and retention
- User consent for voice template creation
- GDPR compliance for biometric data handling

### Challenge Security
- Cryptographically secure random challenge generation
- Sufficient phonetic entropy for voice differentiation
- Challenge expiration and single-use enforcement
- Protection against replay attacks

## Technical Architecture Requirements

### Rust Core Components
- **voicecred-core**: Credential creation, verification, cryptographic operations
- **voicecred-voice**: SpeechBrain integration via PyO3, embedding extraction
- **voicecred-api**: HTTP endpoints, challenge generation, request handling

### Python Integration
- Use PyO3 + Maturin for Rust-Python FFI
- SpeechBrain ECAPA-TDNN model for speaker verification
- Efficient model loading and caching
- Proper error handling across FFI boundary

### Data Formats
- Audio: WAV (16kHz, 16-bit) or MP3 (min 128kbps)
- Embeddings: 192-dimensional float32 vectors
- Credentials: JWT tokens with EdDSA signatures
- Storage: SQLite for development, PostgreSQL for production

## Performance Requirements

### Response Times
- Challenge generation: < 100ms
- Voice embedding extraction: < 2 seconds
- Credential issuance: < 3 seconds
- Voice verification: < 2 seconds

### Accuracy Targets
- False Accept Rate (FAR): < 0.1%
- False Reject Rate (FRR): < 5%
- Equal Error Rate (EER): < 2%
- Minimum audio quality: SNR > 15dB

## Development Phases

### Phase 1: Foundation
- Set up Rust workspace with core crates
- Implement basic credential structures
- Set up PyO3 integration with SpeechBrain
- Create basic API endpoints

### Phase 2: Core Functionality
- Implement voice embedding extraction
- Add credential issuance logic
- Create challenge generation system
- Basic verification pipeline

### Phase 3: Security Hardening
- Add anti-spoofing detection
- Implement liveness verification
- Security audit and penetration testing
- Performance optimization

### Phase 4: Production Readiness
- Add monitoring and logging
- Database optimization
- API rate limiting and authentication
- Documentation and deployment guides

## Testing Requirements

### Unit Tests
- Voice processing functions
- Credential creation and validation
- API endpoint logic
- Error handling scenarios

### Integration Tests
- End-to-end issuance flow
- Complete verification pipeline
- Cross-language FFI boundary testing
- Database operations

### Security Tests
- Spoofing attack resistance
- Credential tampering detection
- Replay attack prevention
- Privacy leak assessment

### Performance Tests
- Load testing with concurrent requests
- Memory usage optimization
- Model loading efficiency
- Audio processing benchmarks

## Success Criteria

The project is complete when:

1. **Functional Requirements Met**
   - Voice credential issuance works end-to-end
   - Challenge-response verification functions correctly
   - All API endpoints respond within performance targets
   - Security measures prevent common attack vectors

2. **Quality Standards Achieved**
   - Code passes all linting and formatting checks
   - Test coverage > 80% for critical paths
   - Documentation covers all public APIs
   - Security audit identifies no critical vulnerabilities

3. **Integration Verified**
   - SpeechBrain models load and process audio correctly
   - Rust-Python FFI operates without memory leaks
   - Database operations are efficient and reliable
   - Error handling is robust across all components

4. **Demonstration Ready**
   - Working demo shows complete issuance flow
   - Verification demo with multiple voice samples
   - Performance metrics meet stated requirements
   - Security features demonstrably functional