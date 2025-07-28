# VoiceCred: Voice Biometric Credentials - Technical Design Document

## Executive Summary

VoiceCred extends World ID's proof-of-personhood concept by adding voice biometric verification capabilities. The system enables users to create verifiable credentials containing their unique voice signatures and allows relying parties to challenge these credentials through voice-based authentication.

## 1. System Architecture

### 1.1 High-Level Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   User Client   │    │ Credential      │    │ Relying Party   │
│                 │    │ Issuer          │    │                 │
│ • Voice Capture │◄──►│ • Challenge Gen │◄──►│ • Verification  │
│ • Credential    │    │ • Voice Process │    │ • Access Control│
│   Storage       │    │ • Credential    │    │ • Challenge Gen │
│ • Audio Submit  │    │   Issuance      │    │ • Result Display│
└─────────────────┘    └─────────────────┘    └─────────────────┘
         │                       │                       │
         └───────────────────────┼───────────────────────┘
                                 │
                    ┌────────────┴──────────────┐
                    │    VoiceCred Platform     │
                    │                           │
                    │ ┌─────────────────────┐   │
                    │ │   API Gateway       │   │
                    │ │ • Authentication    │   │
                    │ │ • Rate Limiting     │   │
                    │ │ • Request Routing   │   │
                    │ └─────────────────────┘   │
                    │                           │
                    │ ┌─────────────────────┐   │
                    │ │   Core Services     │   │
                    │ │ • Credential Mgmt   │   │
                    │ │ • Challenge Service │   │
                    │ │ • Verification      │   │
                    │ └─────────────────────┘   │
                    │                           │
                    │ ┌─────────────────────┐   │
                    │ │  Voice Processing   │   │
                    │ │ • SpeechBrain FFI   │   │
                    │ │ • Embedding Extract │   │
                    │ │ • Anti-Spoofing     │   │
                    │ └─────────────────────┘   │
                    │                           │
                    │ ┌─────────────────────┐   │
                    │ │   Data Layer        │   │
                    │ │ • Credential Store  │   │
                    │ │ • Challenge Cache   │   │
                    │ │ • Audit Logs        │   │
                    │ └─────────────────────┘   │
                    └───────────────────────────┘
```

### 1.2 Component Details

#### 1.2.1 Rust Core (voicecred-core)
**Purpose**: Core credential logic, cryptographic operations, verification algorithms

**Responsibilities**:
- Credential creation and validation using JWT format with EdDSA signatures
- Cryptographic signing and verification of credentials
- Voice template comparison and similarity scoring
- Challenge text generation with entropy analysis
- Secure storage and retrieval of credential metadata

**Key Modules**:
```rust
voicecred_core/
├── src/
│   ├── credential/
│   │   ├── mod.rs           // Public API
│   │   ├── issue.rs         // Credential issuance logic
│   │   ├── verify.rs        // Credential verification
│   │   └── format.rs        // JSON formatting
│   ├── crypto/
│   │   ├── mod.rs           // Cryptographic primitives
│   │   ├── signing.rs       // Digital signatures
│   │   └── hashing.rs       // Secure hashing
│   ├── challenge/
│   │   ├── mod.rs           // Challenge generation
│   │   ├── entropy.rs       // Entropy calculation
│   │   └── phonetics.rs     // Phonetic diversity
│   └── voice/
│       ├── mod.rs           // Voice template handling
│       ├── similarity.rs    // Cosine similarity
│       └── normalization.rs // Embedding normalization
```

#### 1.2.2 Voice Processing (voicecred-voice)
**Purpose**: SpeechBrain integration, voice embedding extraction, anti-spoofing

**Responsibilities**:
- Python-Rust FFI using PyO3
- SpeechBrain model loading and inference
- Audio preprocessing and quality validation
- Voice embedding extraction using ECAPA-TDNN
- Liveness detection and presentation attack detection

**Architecture**:
```rust
voicecred_voice/
├── src/
│   ├── lib.rs               // PyO3 module definition
│   ├── speechbrain.rs       // SpeechBrain wrapper
│   ├── embedding.rs         // Embedding extraction
│   ├── preprocessing.rs     // Audio preprocessing
│   └── antispoofing.rs      // Spoofing detection
├── python/
│   ├── __init__.py
│   ├── speechbrain_wrapper.py // Python SpeechBrain interface
│   ├── models.py            // Model management
│   └── audio_utils.py       // Audio utility functions
└── Cargo.toml               // Maturin configuration
```

#### 1.2.3 API Layer (voicecred-api)
**Purpose**: HTTP endpoints, request handling, external interfaces

**Responsibilities**:
- RESTful API endpoints for issuance and verification
- Request validation and sanitization
- Multipart form handling for audio uploads
- Response formatting and error handling
- Authentication and authorization

**Endpoints**:
```rust
voicecred_api/
├── src/
│   ├── handlers/
│   │   ├── mod.rs           // Handler module
│   │   ├── issuance.rs      // POST /api/v1/credentials/issue
│   │   ├── verification.rs  // POST /api/v1/credentials/verify
│   │   └── challenges.rs    // POST /api/v1/challenges/generate
│   ├── middleware/
│   │   ├── mod.rs           // Middleware module
│   │   ├── auth.rs          // Authentication
│   │   ├── cors.rs          // CORS handling
│   │   └── ratelimit.rs     // Rate limiting
│   ├── models/
│   │   ├── mod.rs           // Request/response models
│   │   ├── requests.rs      // API request structures
│   │   └── responses.rs     // API response structures
│   └── server.rs            // Axum server setup
```

## 2. Data Flow Design

### 2.1 Credential Issuance Flow

```mermaid
sequenceDiagram
    participant User
    participant API
    participant Core
    participant Voice
    participant SpeechBrain
    
    User->>API: POST /challenges/generate
    API->>Core: generate_challenge()
    Core->>API: Challenge{id, text, entropy}
    API->>User: Challenge response
    
    User->>API: POST /credentials/issue {audio, challenge_id}
    API->>Voice: validate_audio(audio)
    Voice->>Voice: preprocess_audio()
    Voice->>SpeechBrain: extract_embedding()
    SpeechBrain->>Voice: embedding_vector
    Voice->>API: ProcessedAudio{embedding, quality}
    
    API->>Core: create_credential(embedding, challenge_id)
    Core->>Core: validate_challenge()
    Core->>Core: create_jwt_credential()
    Core->>Core: sign_credential()
    Core->>API: SignedCredential
    API->>User: Credential response
```

### 2.2 Voice Verification Flow

```mermaid
sequenceDiagram
    participant User
    participant RP as Relying Party
    participant API
    participant Core
    participant Voice
    participant DB as Database
    
    RP->>API: POST /challenges/generate
    API->>Core: generate_verification_challenge()
    Core->>API: Challenge{id, text}
    API->>RP: Challenge response
    RP->>User: Present challenge
    
    User->>RP: Audio + Credential
    RP->>API: POST /credentials/verify {audio, credential, challenge_id}
    
    API->>Core: validate_credential(credential)
    Core->>Core: verify_signature()
    Core->>API: CredentialValid{template}
    
    API->>Voice: extract_embedding(audio)
    Voice->>API: NewEmbedding
    
    API->>Core: compare_embeddings(template, new_embedding)
    Core->>Core: cosine_similarity()
    Core->>API: SimilarityScore
    
    API->>DB: log_verification_attempt()
    API->>RP: VerificationResult{verified, confidence}
```

## 3. Security Model

### 3.1 Threat Model

**Threats Addressed**:
1. **Voice Spoofing**: Synthetic or cloned voice attacks
2. **Replay Attacks**: Recorded audio playback
3. **Credential Forgery**: Tampered or fake credentials
4. **Privacy Breaches**: Voice template reconstruction
5. **Presentation Attacks**: Non-live audio submission

**Trust Assumptions**:
- Credential issuers are trusted entities
- Client devices can capture audio securely
- Network communication is protected by TLS
- Database storage implements encryption at rest

### 3.2 Security Controls

#### 3.2.1 Voice Template Security
```rust
// Non-reversible embedding extraction
pub struct VoiceTemplate {
    embedding: Vec<f32>,        // ECAPA-TDNN embedding (192-dimensional)
    confidence: f32,            // Extraction confidence score
    version: String,            // Model version used
    created_at: DateTime<Utc>,  // Timestamp
}

impl VoiceTemplate {
    // No methods to reconstruct original audio
    pub fn similarity(&self, other: &VoiceTemplate) -> f32 {
        cosine_similarity(&self.embedding, &other.embedding)
    }
    
    pub fn is_compatible(&self, other: &VoiceTemplate) -> bool {
        self.version == other.version && 
        self.normalization == other.normalization
    }
}
```

#### 3.2.2 Anti-Spoofing Architecture
```rust
pub struct AntiSpoofingResult {
    is_live: bool,              // Liveness detection result
    confidence: f32,            // Confidence score (0.0-1.0)
    spoofing_type: Option<SpoofingType>, // Detected attack type
    quality_score: f32,         // Audio quality assessment
}

pub enum SpoofingType {
    Synthetic,      // AI-generated speech
    Replay,         // Recorded playback
    VoiceConversion, // Voice conversion attack
    TextToSpeech,   // TTS generated
}

impl AntiSpoofingDetector {
    pub fn analyze_audio(&self, audio: &AudioBuffer) -> AntiSpoofingResult {
        // Multi-layer spoofing detection
        let spectral_analysis = self.analyze_spectral_features(audio);
        let temporal_analysis = self.analyze_temporal_patterns(audio);
        let neural_analysis = self.neural_spoofing_detector.predict(audio);
        
        self.combine_results(spectral_analysis, temporal_analysis, neural_analysis)
    }
}
```

#### 3.2.3 Challenge Security
```rust
pub struct Challenge {
    id: Uuid,
    text: String,
    entropy_bits: u32,          // Phonetic entropy
    phoneme_diversity: f32,     // Phoneme distribution score
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    used: bool,                 // Single-use enforcement
}

impl ChallengeGenerator {
    pub fn generate_challenge(&self, min_entropy: u32) -> Challenge {
        let text = self.select_high_entropy_text(min_entropy);
        let entropy = self.calculate_phonetic_entropy(&text);
        let diversity = self.calculate_phoneme_diversity(&text);
        
        Challenge {
            id: Uuid::new_v4(),
            text,
            entropy_bits: entropy,
            phoneme_diversity: diversity,
            created_at: Utc::now(),
            expires_at: Utc::now() + Duration::hours(1),
            used: false,
        }
    }
}
```

### 3.3 Privacy Protection

#### 3.3.1 Data Minimization
- Raw audio files are never stored permanently
- Voice templates are non-reversible embeddings
- Temporary files are securely deleted after processing
- Minimal metadata collection (no PII in voice templates)

#### 3.3.2 Local Processing
```rust
pub struct LocalVoiceProcessor {
    model: Arc<SpeechBrainModel>,
    temp_dir: TempDir,
}

impl LocalVoiceProcessor {
    pub async fn process_audio(&self, audio_data: Vec<u8>) -> Result<VoiceTemplate> {
        // Create secure temporary file
        let temp_file = self.temp_dir.create_temp_file()?;
        temp_file.write_all(&audio_data)?;
        
        // Process locally without external API calls
        let embedding = self.model.extract_embedding(&temp_file).await?;
        
        // Secure cleanup
        temp_file.secure_delete()?;
        
        Ok(VoiceTemplate::new(embedding))
    }
}
```

## 4. Performance Design

### 4.1 Performance Requirements

| Operation | Target | Measurement |
|-----------|--------|-------------|
| Challenge Generation | < 100ms | Server response time |
| Audio Upload | < 1s | For 10MB file |
| Embedding Extraction | < 2s | Including preprocessing |
| Credential Issuance | < 3s | End-to-end |
| Voice Verification | < 2s | Including similarity |

### 4.2 Optimization Strategies

#### 4.2.1 Model Caching
```rust
pub struct ModelCache {
    speechbrain_model: Arc<Mutex<Option<SpeechBrainModel>>>,
    antispoofing_model: Arc<Mutex<Option<AntiSpoofingModel>>>,
    cache_timeout: Duration,
}

impl ModelCache {
    pub async fn get_speechbrain_model(&self) -> Result<Arc<SpeechBrainModel>> {
        let mut cache = self.speechbrain_model.lock().await;
        
        if cache.is_none() {
            *cache = Some(SpeechBrainModel::load().await?);
        }
        
        Ok(Arc::clone(cache.as_ref().unwrap()))
    }
}
```

#### 4.2.2 Concurrent Processing
```rust
pub async fn batch_process_audio(
    audio_files: Vec<AudioFile>
) -> Result<Vec<VoiceTemplate>> {
    let semaphore = Arc::new(Semaphore::new(4)); // Limit concurrent processing
    
    let tasks: Vec<_> = audio_files
        .into_iter()
        .map(|audio| {
            let sem = Arc::clone(&semaphore);
            tokio::spawn(async move {
                let _permit = sem.acquire().await.unwrap();
                process_single_audio(audio).await
            })
        })
        .collect();
    
    futures::future::try_join_all(tasks).await
}
```

## 5. Error Handling Strategy

### 5.1 Error Categories
```rust
#[derive(Debug, thiserror::Error)]
pub enum VoiceCredError {
    #[error("Audio processing failed: {0}")]
    AudioProcessing(#[from] AudioError),
    
    #[error("SpeechBrain model error: {0}")]
    SpeechBrain(String),
    
    #[error("Credential validation failed: {0}")]
    CredentialValidation(String),
    
    #[error("Anti-spoofing detection failed: {0}")]
    AntiSpoofing(String),
    
    #[error("Insufficient audio quality: {0}")]
    AudioQuality(String),
    
    #[error("Challenge expired or invalid")]
    InvalidChallenge,
    
    #[error("Voice verification failed: similarity {similarity} below threshold {threshold}")]
    VoiceVerificationFailed { similarity: f32, threshold: f32 },
}
```

### 5.2 Graceful Degradation
```rust
pub struct VerificationResult {
    pub verified: bool,
    pub confidence: f32,
    pub fallback_used: bool,
    pub error_details: Option<String>,
}

impl VoiceVerifier {
    pub async fn verify_with_fallback(
        &self,
        audio: AudioBuffer,
        credential: &Credential,
    ) -> VerificationResult {
        // Primary verification path
        match self.verify_primary(audio.clone(), credential).await {
            Ok(result) => result,
            Err(e) => {
                // Fallback to simpler verification
                warn!("Primary verification failed: {}, using fallback", e);
                self.verify_fallback(audio, credential).await
            }
        }
    }
}
```

## 6. Deployment Architecture

### 6.1 Container Strategy
```dockerfile
# Multi-stage build for optimized container
FROM python:3.11-slim as python-builder
RUN pip install speechbrain torch
COPY voicecred-voice/python/ /app/python/

FROM rust:1.74 as rust-builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM python:3.11-slim
COPY --from=python-builder /usr/local/lib/python3.11/site-packages /usr/local/lib/python3.11/site-packages
COPY --from=rust-builder /app/target/release/voicecred-server /usr/local/bin/
EXPOSE 8080
CMD ["voicecred-server"]
```

### 6.2 Scaling Considerations
- Horizontal scaling via load balancer
- Database connection pooling (SQLite → PostgreSQL)
- Redis for distributed challenge caching
- CDN for static challenge text assets
- Monitoring via OpenTelemetry integration

## 7. Testing Strategy

### 7.1 Test Pyramid
```
                    E2E Tests (5%)
                 ┌─────────────────┐
                 │ Full workflows  │
                 │ Security tests  │
                 └─────────────────┘
               Integration Tests (20%)
            ┌─────────────────────────┐
            │ FFI boundary tests      │
            │ Database operations     │
            │ API endpoint tests      │
            └─────────────────────────┘
           Unit Tests (75%)
    ┌─────────────────────────────────┐
    │ Voice processing functions      │
    │ Credential validation logic     │
    │ Cryptographic operations        │
    │ Error handling scenarios        │
    └─────────────────────────────────┘
```

### 7.2 Security Testing
```rust
#[cfg(test)]
mod security_tests {
    use super::*;
    
    #[tokio::test]
    async fn test_replay_attack_detection() {
        let processor = VoiceProcessor::new();
        let original_audio = load_test_audio("legitimate_voice.wav");
        
        // First verification should succeed
        let result1 = processor.verify_audio(&original_audio).await.unwrap();
        assert!(result1.is_live);
        
        // Replay should be detected
        let result2 = processor.verify_audio(&original_audio).await.unwrap();
        assert!(!result2.is_live);
        assert_eq!(result2.spoofing_type, Some(SpoofingType::Replay));
    }
    
    #[tokio::test]
    async fn test_synthetic_voice_detection() {
        let processor = VoiceProcessor::new();
        let synthetic_audio = load_test_audio("synthetic_voice.wav");
        
        let result = processor.verify_audio(&synthetic_audio).await.unwrap();
        assert!(!result.is_live);
        assert_eq!(result.spoofing_type, Some(SpoofingType::Synthetic));
    }
}
```

## 8. Monitoring and Observability

### 8.1 Key Metrics
- **Performance**: Request latency, throughput, error rates
- **Security**: Spoofing attempts, verification failures, credential validations
- **Business**: Issuance rates, verification success rates, user adoption

### 8.2 Logging Strategy
```rust
use tracing::{info, warn, error, instrument};

#[instrument(skip(audio_data))]
pub async fn process_voice_credential(
    audio_data: Vec<u8>,
    challenge_id: Uuid,
) -> Result<Credential> {
    info!("Starting voice credential processing");
    
    let audio_quality = assess_audio_quality(&audio_data)?;
    info!("Audio quality score: {}", audio_quality);
    
    if audio_quality < MIN_QUALITY_THRESHOLD {
        warn!("Audio quality below threshold: {}", audio_quality);
        return Err(VoiceCredError::AudioQuality(format!(
            "Quality {} below minimum {}", 
            audio_quality, 
            MIN_QUALITY_THRESHOLD
        )));
    }
    
    // Processing continues...
    info!("Voice credential processing completed successfully");
    Ok(credential)
}
```

This design document provides a comprehensive technical foundation for implementing the VoiceCred system with robust security, performance, and maintainability considerations.