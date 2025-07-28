//! Error types for VoiceCred core functionality

use thiserror::Error;

/// Result type alias for VoiceCred operations
pub type Result<T> = std::result::Result<T, VoiceCredError>;

/// Main error type for VoiceCred operations
#[derive(Debug, Error)]
pub enum VoiceCredError {
    #[error("Audio processing failed: {0}")]
    AudioProcessing(String),

    #[error("SpeechBrain model error: {0}")]
    SpeechBrain(String),

    #[error("Credential validation failed: {0}")]
    CredentialValidation(String),

    #[error("Anti-spoofing detection failed: {0}")]
    AntiSpoofing(String),

    #[error("Insufficient audio quality: score {score} below threshold {threshold}")]
    AudioQuality { score: f32, threshold: f32 },

    #[error("Challenge expired or invalid: {0}")]
    InvalidChallenge(String),

    #[error("Voice verification failed: similarity {similarity} below threshold {threshold}")]
    VoiceVerificationFailed { similarity: f32, threshold: f32 },

    #[error("Cryptographic operation failed: {0}")]
    Cryptographic(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("UUID parsing error: {0}")]
    Uuid(#[from] uuid::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl VoiceCredError {
    /// Create a new audio processing error
    pub fn audio_processing<S: Into<String>>(msg: S) -> Self {
        Self::AudioProcessing(msg.into())
    }

    /// Create a new SpeechBrain error
    pub fn speechbrain<S: Into<String>>(msg: S) -> Self {
        Self::SpeechBrain(msg.into())
    }

    /// Create a new credential validation error
    pub fn credential_validation<S: Into<String>>(msg: S) -> Self {
        Self::CredentialValidation(msg.into())
    }

    /// Create a new anti-spoofing error
    pub fn anti_spoofing<S: Into<String>>(msg: S) -> Self {
        Self::AntiSpoofing(msg.into())
    }

    /// Create a new invalid challenge error
    pub fn invalid_challenge<S: Into<String>>(msg: S) -> Self {
        Self::InvalidChallenge(msg.into())
    }

    /// Create a new cryptographic error
    pub fn cryptographic<S: Into<String>>(msg: S) -> Self {
        Self::Cryptographic(msg.into())
    }

    /// Create a new internal error
    pub fn internal<S: Into<String>>(msg: S) -> Self {
        Self::Internal(msg.into())
    }
}
