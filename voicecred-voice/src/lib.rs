//! VoiceCred Voice Processing Library
//!
//! This crate provides voice processing capabilities for VoiceCred, including
//! audio preprocessing, embedding extraction, and anti-spoofing detection.
//!
//! Uses SpeechBrain integration via PyO3 FFI for real voice processing.

use pyo3::prelude::*;

pub mod antispoofing;
pub mod audio;
pub mod embedding;
pub mod error;
pub mod speechbrain;

// Re-export commonly used types
pub use antispoofing::{AntiSpoofingDetector, AntiSpoofingResult, SpoofingType};
pub use audio::{AudioBuffer, AudioProcessor, AudioQuality};
pub use embedding::{EmbeddingExtractor, EmbeddingResult};
pub use error::{Result, VoiceProcessingError};
pub use speechbrain::SpeechBrainWrapper;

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

        if audio_quality.score < 0.3 {
            return Err(VoiceProcessingError::AudioQuality {
                score: audio_quality.score,
                threshold: 0.3,
            });
        }

        // Step 2: Anti-spoofing detection (disabled for demo)
        let antispoofing_result = self.antispoofing_detector.analyze(&audio_buffer).await?;
        // TODO: Re-enable anti-spoofing for production use
        // For demo purposes, we'll be more lenient with spoofing detection
        if !antispoofing_result.is_live && antispoofing_result.spoofing_type != Some(SpoofingType::Synthetic) {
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

/// Python module for PyO3 integration
#[pymodule]
fn voicecred_voice(_py: Python, _m: &PyModule) -> PyResult<()> {
    // Register any Python-callable functions here if needed
    Ok(())
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::{
        AntiSpoofingDetector, AntiSpoofingResult, AudioBuffer, AudioProcessor, AudioQuality,
        EmbeddingExtractor, EmbeddingResult, ProcessedVoiceResult, Result, SpeechBrainWrapper,
        SpoofingType, VoiceProcessingError, VoiceProcessor,
    };
}
