//! Voice template handling and comparison logic

use crate::error::{Result, VoiceCredError};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Normalization type for voice embeddings
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NormType {
    /// L2 normalization (unit vector)
    L2,
    /// Min-max normalization
    MinMax,
    /// Z-score normalization
    ZScore,
}

/// Voice template containing non-reversible voice embedding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceTemplate {
    /// Voice embedding vector (192-dimensional ECAPA-TDNN)
    pub embedding: Vec<f32>,
    /// Normalization method applied
    pub normalization: NormType,
    /// Model version used for extraction
    pub version: String,
    /// Template creation timestamp
    pub created_at: DateTime<Utc>,
}

impl VoiceTemplate {
    /// Create a new voice template
    pub fn new(embedding: Vec<f32>, normalization: NormType, version: String) -> Self {
        Self {
            embedding,
            normalization,
            version,
            created_at: Utc::now(),
        }
    }

    /// Check if this template is compatible with another for comparison
    pub fn is_compatible(&self, other: &VoiceTemplate) -> bool {
        self.version == other.version
            && self.normalization == other.normalization
            && self.embedding.len() == other.embedding.len()
    }

    /// Get the dimensionality of the embedding
    pub fn dimension(&self) -> usize {
        self.embedding.len()
    }

    /// Validate the embedding vector
    pub fn validate(&self) -> Result<()> {
        if self.embedding.is_empty() {
            return Err(VoiceCredError::internal("Empty embedding vector"));
        }

        if self.embedding.len() != 192 {
            return Err(VoiceCredError::internal(format!(
                "Invalid embedding dimension: expected 192, got {}",
                self.embedding.len()
            )));
        }

        // Check for NaN or infinite values
        for (i, &value) in self.embedding.iter().enumerate() {
            if !value.is_finite() {
                return Err(VoiceCredError::internal(format!(
                    "Invalid embedding value at index {}: {}",
                    i, value
                )));
            }
        }

        Ok(())
    }
}

/// Voice comparator for similarity calculations
#[derive(Debug)]
pub struct VoiceComparator {
    /// Similarity threshold for positive matches
    threshold: f32,
}

impl VoiceComparator {
    /// Create a new voice comparator with default threshold
    pub fn new() -> Self {
        Self { threshold: 0.75 }
    }

    /// Create a new voice comparator with custom threshold
    pub fn with_threshold(threshold: f32) -> Self {
        Self { threshold }
    }

    /// Calculate cosine similarity between two voice templates
    pub fn cosine_similarity(
        &self,
        template1: &VoiceTemplate,
        template2: &VoiceTemplate,
    ) -> Result<f32> {
        if !template1.is_compatible(template2) {
            return Err(VoiceCredError::internal(
                "Incompatible voice templates for comparison",
            ));
        }

        let embedding1 = &template1.embedding;
        let embedding2 = &template2.embedding;

        let dot_product: f32 = embedding1
            .iter()
            .zip(embedding2.iter())
            .map(|(a, b)| a * b)
            .sum();

        let norm1: f32 = embedding1.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm2: f32 = embedding2.iter().map(|x| x * x).sum::<f32>().sqrt();

        if norm1 == 0.0 || norm2 == 0.0 {
            return Err(VoiceCredError::internal("Zero-norm embedding vector"));
        }

        Ok(dot_product / (norm1 * norm2))
    }

    /// Compare two voice templates and return verification result
    pub fn compare(
        &self,
        template1: &VoiceTemplate,
        template2: &VoiceTemplate,
    ) -> Result<VoiceVerificationResult> {
        let similarity = self.cosine_similarity(template1, template2)?;
        let verified = similarity >= self.threshold;

        Ok(VoiceVerificationResult {
            similarity,
            threshold: self.threshold,
            verified,
            compatible: template1.is_compatible(template2),
        })
    }
}

impl Default for VoiceComparator {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of voice verification comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceVerificationResult {
    /// Similarity score (0.0 to 1.0)
    pub similarity: f32,
    /// Threshold used for verification
    pub threshold: f32,
    /// Whether verification passed
    pub verified: bool,
    /// Whether templates were compatible for comparison
    pub compatible: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_template(values: Vec<f32>) -> VoiceTemplate {
        VoiceTemplate::new(values, NormType::L2, "test-v1.0".to_string())
    }

    #[test]
    fn test_voice_template_creation() {
        let embedding = vec![0.1; 192];
        let template = create_test_template(embedding.clone());

        assert_eq!(template.embedding, embedding);
        assert_eq!(template.normalization, NormType::L2);
        assert_eq!(template.version, "test-v1.0");
        assert_eq!(template.dimension(), 192);
    }

    #[test]
    fn test_voice_template_validation() {
        let valid_template = create_test_template(vec![0.1; 192]);
        assert!(valid_template.validate().is_ok());

        let invalid_template = create_test_template(vec![0.1; 100]); // Wrong dimension
        assert!(invalid_template.validate().is_err());

        let nan_template = create_test_template(vec![f32::NAN; 192]);
        assert!(nan_template.validate().is_err());
    }

    #[test]
    fn test_template_compatibility() {
        let template1 = create_test_template(vec![0.1; 192]);
        let template2 = create_test_template(vec![0.2; 192]);
        let template3 =
            VoiceTemplate::new(vec![0.1; 192], NormType::MinMax, "test-v1.0".to_string());

        assert!(template1.is_compatible(&template2));
        assert!(!template1.is_compatible(&template3)); // Different normalization
    }

    #[test]
    fn test_cosine_similarity() {
        let comparator = VoiceComparator::new();

        // Identical vectors should have similarity 1.0
        let template1 = create_test_template(vec![1.0, 0.0]);
        let template2 = create_test_template(vec![1.0, 0.0]);
        let similarity = comparator
            .cosine_similarity(&template1, &template2)
            .unwrap();
        assert!((similarity - 1.0).abs() < 1e-6);

        // Orthogonal vectors should have similarity 0.0
        let template3 = create_test_template(vec![1.0, 0.0]);
        let template4 = create_test_template(vec![0.0, 1.0]);
        let similarity = comparator
            .cosine_similarity(&template3, &template4)
            .unwrap();
        assert!(similarity.abs() < 1e-6);
    }

    #[test]
    fn test_voice_comparison() {
        let comparator = VoiceComparator::with_threshold(0.8);

        let template1 = create_test_template(vec![1.0; 192]);
        let template2 = create_test_template(vec![0.9; 192]);

        let result = comparator.compare(&template1, &template2).unwrap();
        assert!(result.similarity > 0.0);
        assert_eq!(result.threshold, 0.8);
        assert!(result.compatible);
    }
}
