//! VoiceCred Voice Processing Library
//!
//! This crate provides voice processing capabilities for VoiceCred, including
//! audio preprocessing, embedding extraction, and anti-spoofing detection.
//! 
//! Note: SpeechBrain integration via PyO3 FFI is temporarily disabled to avoid
//! Python version compatibility issues. The Rust-level functionality remains intact.

// use pyo3::prelude::*;

pub mod audio;
pub mod embedding;
pub mod error;
pub mod speechbrain;
pub mod antispoofing;

// Re-export commonly used types
pub use audio::{AudioBuffer, AudioProcessor, AudioQuality};
pub use embedding::{EmbeddingExtractor, EmbeddingResult};
pub use error::{Result, VoiceProcessingError};
pub use speechbrain::SpeechBrainWrapper;
pub use antispoofing::{AntiSpoofingDetector, AntiSpoofingResult, SpoofingType};

/// Voice processing facade that combines all functionality
#[derive(Debug)]
pub struct VoiceProcessor {
    audio_processor: AudioProcessor,
    embedding_extractor: EmbeddingExtractor,
    antispoofing_detector: AntiSpoofingDetector,
}

impl VoiceProcessor {
    /// Create a new voice processor
    pub async fn new() -> Result<Self> {
        Ok(Self {
            audio_processor: AudioProcessor::new(),
            embedding_extractor: EmbeddingExtractor::new().await?,
            antispoofing_detector: AntiSpoofingDetector::new().await?,
        })
    }

    /// Process audio and extract voice embedding with anti-spoofing
    pub async fn process_audio(&self, audio_data: Vec<u8>) -> Result<ProcessedVoiceResult> {
        // Step 1: Audio preprocessing and quality assessment
        let audio_buffer = self.audio_processor.preprocess(audio_data)?;
        let audio_quality = self.audio_processor.assess_quality(&audio_buffer)?;

        if audio_quality.score < 0.5 {
            return Err(VoiceProcessingError::AudioQuality {
                score: audio_quality.score,
                threshold: 0.5,
            });
        }

        // Step 2: Anti-spoofing detection
        let antispoofing_result = self.antispoofing_detector.analyze(&audio_buffer).await?;
        if !antispoofing_result.is_live {
            return Err(VoiceProcessingError::AntiSpoofing(format!(
                "Spoofing detected: {:?}",
                antispoofing_result.spoofing_type
            )));
        }

        // Step 3: Voice embedding extraction
        let embedding_result = self.embedding_extractor.extract(&audio_buffer).await?;

        Ok(ProcessedVoiceResult {
            embedding: embedding_result.embedding,
            audio_quality,
            antispoofing_result,
            processing_time: embedding_result.processing_time,
        })
    }
}

/// Result of complete voice processing
#[derive(Debug, Clone)]
pub struct ProcessedVoiceResult {
    /// Extracted voice embedding
    pub embedding: voicecred_core::VoiceTemplate,
    /// Audio quality assessment
    pub audio_quality: AudioQuality,
    /// Anti-spoofing detection result
    pub antispoofing_result: AntiSpoofingResult,
    /// Processing time in milliseconds
    pub processing_time: u64,
}

// TODO: Re-enable Python bindings once PyO3 Python 3.13 compatibility is resolved
// For now, focusing on the Rust-level voice processing functionality

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::{
        AntiSpoofingDetector, AntiSpoofingResult, AudioBuffer, AudioProcessor, AudioQuality,
        EmbeddingExtractor, EmbeddingResult, ProcessedVoiceResult, Result, SpeechBrainWrapper,
        SpoofingType, VoiceProcessingError, VoiceProcessor,
    };
}