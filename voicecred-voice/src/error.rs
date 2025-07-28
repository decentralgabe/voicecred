//! Error types for voice processing operations

use thiserror::Error;

/// Result type alias for voice processing operations
pub type Result<T> = std::result::Result<T, VoiceProcessingError>;

/// Main error type for voice processing operations
#[derive(Debug, Error)]
pub enum VoiceProcessingError {
    #[error("Audio format error: {0}")]
    AudioFormat(String),

    #[error("Audio quality insufficient: score {score} below threshold {threshold}")]
    AudioQuality { score: f32, threshold: f32 },

    #[error("SpeechBrain error: {0}")]
    SpeechBrain(String),

    // #[error("Python integration error: {0}")]
    // Python(#[from] pyo3::PyErr),

    #[error("Anti-spoofing detection failed: {0}")]
    AntiSpoofing(String),

    #[error("Model loading error: {0}")]
    ModelLoading(String),

    #[error("Audio preprocessing error: {0}")]
    Preprocessing(String),

    #[error("Embedding extraction error: {0}")]
    EmbeddingExtraction(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Core error: {0}")]
    Core(#[from] voicecred_core::VoiceCredError),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl VoiceProcessingError {
    /// Create a new audio format error
    pub fn audio_format<S: Into<String>>(msg: S) -> Self {
        Self::AudioFormat(msg.into())
    }

    /// Create a new SpeechBrain error
    pub fn speechbrain<S: Into<String>>(msg: S) -> Self {
        Self::SpeechBrain(msg.into())
    }

    /// Create a new anti-spoofing error
    pub fn anti_spoofing<S: Into<String>>(msg: S) -> Self {
        Self::AntiSpoofing(msg.into())
    }

    /// Create a new model loading error
    pub fn model_loading<S: Into<String>>(msg: S) -> Self {
        Self::ModelLoading(msg.into())
    }

    /// Create a new preprocessing error
    pub fn preprocessing<S: Into<String>>(msg: S) -> Self {
        Self::Preprocessing(msg.into())
    }

    /// Create a new embedding extraction error
    pub fn embedding_extraction<S: Into<String>>(msg: S) -> Self {
        Self::EmbeddingExtraction(msg.into())
    }

    /// Create a new internal error
    pub fn internal<S: Into<String>>(msg: S) -> Self {
        Self::Internal(msg.into())
    }
}