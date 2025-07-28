//! Voice embedding extraction and management

use crate::{
    audio::AudioBuffer,
    error::{Result, VoiceProcessingError},
    speechbrain::SpeechBrainWrapper,
};
use std::time::Instant;
use voicecred_core::{VoiceTemplate, voice::NormType};

/// Result of embedding extraction
#[derive(Debug, Clone)]
pub struct EmbeddingResult {
    /// Extracted voice template
    pub embedding: VoiceTemplate,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
    /// Processing time in milliseconds
    pub processing_time: u64,
}

/// Voice embedding extractor using SpeechBrain
#[derive(Debug)]
pub struct EmbeddingExtractor {
    /// SpeechBrain wrapper
    speechbrain: SpeechBrainWrapper,
    /// Normalization method to apply
    normalization: NormType,
}

impl EmbeddingExtractor {
    /// Create a new embedding extractor
    pub async fn new() -> Result<Self> {
        let mut speechbrain = SpeechBrainWrapper::new();
        speechbrain.initialize().await?;

        Ok(Self {
            speechbrain,
            normalization: NormType::L2,
        })
    }

    /// Extract voice embedding from audio buffer
    pub async fn extract(&self, audio_buffer: &AudioBuffer) -> Result<EmbeddingResult> {
        let start_time = Instant::now();

        // Extract raw embedding using SpeechBrain
        let raw_embedding = self.speechbrain.extract_embedding(audio_buffer).await?;

        // Apply normalization
        let normalized_embedding = self.normalize_embedding(raw_embedding)?;

        // Calculate confidence based on embedding properties
        let confidence = self.calculate_confidence(&normalized_embedding);

        // Create voice template
        let voice_template = VoiceTemplate::new(
            normalized_embedding,
            self.normalization.clone(),
            self.speechbrain.model_version().to_string(),
        );

        let processing_time = start_time.elapsed().as_millis() as u64;

        Ok(EmbeddingResult {
            embedding: voice_template,
            confidence,
            processing_time,
        })
    }

    /// Normalize embedding vector
    fn normalize_embedding(&self, embedding: Vec<f32>) -> Result<Vec<f32>> {
        match self.normalization {
            NormType::L2 => {
                let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
                if norm == 0.0 {
                    return Err(VoiceProcessingError::embedding_extraction(
                        "Cannot normalize zero vector".to_string()
                    ));
                }
                Ok(embedding.iter().map(|x| x / norm).collect())
            }
            NormType::MinMax => {
                let min_val = embedding.iter().fold(f32::INFINITY, |a, &b| a.min(b));
                let max_val = embedding.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
                let range = max_val - min_val;
                
                if range == 0.0 {
                    return Ok(vec![0.0; embedding.len()]);
                }
                
                Ok(embedding.iter().map(|x| (x - min_val) / range).collect())
            }
            NormType::ZScore => {
                let mean: f32 = embedding.iter().sum::<f32>() / embedding.len() as f32;
                let variance: f32 = embedding.iter()
                    .map(|x| (x - mean).powi(2))
                    .sum::<f32>() / embedding.len() as f32;
                let std_dev = variance.sqrt();
                
                if std_dev == 0.0 {
                    return Ok(vec![0.0; embedding.len()]);
                }
                
                Ok(embedding.iter().map(|x| (x - mean) / std_dev).collect())
            }
        }
    }

    /// Calculate confidence score based on embedding properties
    fn calculate_confidence(&self, embedding: &[f32]) -> f32 {
        // Simple confidence calculation based on vector properties
        let mean_abs: f32 = embedding.iter().map(|x| x.abs()).sum::<f32>() / embedding.len() as f32;
        let variance: f32 = {
            let mean: f32 = embedding.iter().sum::<f32>() / embedding.len() as f32;
            embedding.iter()
                .map(|x| (x - mean).powi(2))
                .sum::<f32>() / embedding.len() as f32
        };
        
        // Higher variance and reasonable magnitude suggest better quality
        let confidence = (variance * 10.0 + mean_abs).min(1.0).max(0.0);
        confidence
    }

    /// Get the model version used for extraction
    pub fn model_version(&self) -> &str {
        self.speechbrain.model_version()
    }

    /// Change normalization method
    pub fn set_normalization(&mut self, normalization: NormType) {
        self.normalization = normalization;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_l2_normalization() {
        let extractor = EmbeddingExtractor {
            speechbrain: SpeechBrainWrapper::new(),
            normalization: NormType::L2,
        };

        let embedding = vec![3.0, 4.0, 0.0];
        let normalized = extractor.normalize_embedding(embedding).unwrap();
        
        // L2 norm should be 1.0
        let norm: f32 = normalized.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_confidence_calculation() {
        let extractor = EmbeddingExtractor {
            speechbrain: SpeechBrainWrapper::new(),
            normalization: NormType::L2,
        };

        let embedding = vec![0.1, 0.2, -0.1, 0.3, -0.2];
        let confidence = extractor.calculate_confidence(&embedding);
        
        assert!(confidence >= 0.0 && confidence <= 1.0);
    }
}