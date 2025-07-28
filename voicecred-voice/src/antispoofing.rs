//! Anti-spoofing detection for voice authentication

use crate::{
    audio::AudioBuffer,
    error::{Result, VoiceProcessingError},
};
use serde::{Deserialize, Serialize};

/// Types of spoofing attacks that can be detected
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SpoofingType {
    /// AI-generated synthetic speech
    Synthetic,
    /// Recorded audio playback
    Replay,
    /// Voice conversion attack
    VoiceConversion,
    /// Text-to-speech generated audio
    TextToSpeech,
    /// Unknown spoofing type
    Unknown,
}

/// Result of anti-spoofing analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AntiSpoofingResult {
    /// Whether the audio is determined to be live/genuine
    pub is_live: bool,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
    /// Detected spoofing type (if any)
    pub spoofing_type: Option<SpoofingType>,
    /// Audio quality score that affects reliability
    pub quality_score: f32,
    /// Processing time in milliseconds
    pub processing_time: u64,
}

/// Anti-spoofing detector using multiple detection methods
#[derive(Debug)]
pub struct AntiSpoofingDetector {
    /// Confidence threshold for spoofing detection
    spoofing_threshold: f32,
    /// Whether to use spectral analysis
    use_spectral_analysis: bool,
    /// Whether to use temporal analysis
    use_temporal_analysis: bool,
}

impl AntiSpoofingDetector {
    /// Create a new anti-spoofing detector
    pub async fn new() -> Result<Self> {
        Ok(Self {
            spoofing_threshold: 0.7,
            use_spectral_analysis: true,
            use_temporal_analysis: true,
        })
    }

    /// Create detector with custom settings
    pub fn with_settings(
        spoofing_threshold: f32,
        use_spectral_analysis: bool,
        use_temporal_analysis: bool,
    ) -> Self {
        Self {
            spoofing_threshold,
            use_spectral_analysis,
            use_temporal_analysis,
        }
    }

    /// Analyze audio buffer for spoofing attacks
    pub async fn analyze(&self, audio_buffer: &AudioBuffer) -> Result<AntiSpoofingResult> {
        let start_time = std::time::Instant::now();

        let mut overall_confidence: f32 = 1.0;
        let mut detected_spoofing_type = None;

        // Spectral analysis for synthetic speech detection
        if self.use_spectral_analysis {
            let spectral_result = self.analyze_spectral_features(audio_buffer)?;
            if !spectral_result.is_live {
                overall_confidence = overall_confidence.min(spectral_result.confidence);
                detected_spoofing_type = spectral_result.spoofing_type;
            }
        }

        // Temporal analysis for replay detection
        if self.use_temporal_analysis {
            let temporal_result = self.analyze_temporal_patterns(audio_buffer)?;
            if !temporal_result.is_live {
                overall_confidence = overall_confidence.min(temporal_result.confidence);
                if detected_spoofing_type.is_none() {
                    detected_spoofing_type = temporal_result.spoofing_type;
                }
            }
        }

        // Calculate quality score
        let quality_score = self.calculate_quality_score(audio_buffer);

        // Final determination
        let is_live = overall_confidence >= self.spoofing_threshold;
        let processing_time = start_time.elapsed().as_millis() as u64;

        Ok(AntiSpoofingResult {
            is_live,
            confidence: overall_confidence,
            spoofing_type: if is_live { None } else { detected_spoofing_type },
            quality_score,
            processing_time,
        })
    }

    /// Analyze spectral features to detect synthetic speech
    fn analyze_spectral_features(&self, audio_buffer: &AudioBuffer) -> Result<AntiSpoofingResult> {
        // Simplified spectral analysis - in practice would use more sophisticated methods
        let samples = &audio_buffer.samples;
        
        // Calculate spectral flatness (measure of how tone-like vs noise-like)
        let spectral_flatness = self.calculate_spectral_flatness(samples);
        
        // Calculate zero crossing rate
        let zcr = self.calculate_zero_crossing_rate(samples);
        
        // Simple heuristics for synthetic speech detection
        let mut confidence: f32 = 1.0;
        let mut spoofing_type = None;

        // Synthetic speech often has unnaturally uniform spectral characteristics
        if spectral_flatness > 0.8 {
            confidence = 0.3;
            spoofing_type = Some(SpoofingType::Synthetic);
        }

        // Unnatural zero crossing rate can indicate TTS
        if zcr < 0.01 || zcr > 0.3 {
            confidence = confidence.min(0.4);
            if spoofing_type.is_none() {
                spoofing_type = Some(SpoofingType::TextToSpeech);
            }
        }

        Ok(AntiSpoofingResult {
            is_live: confidence >= self.spoofing_threshold,
            confidence,
            spoofing_type,
            quality_score: 0.8, // Placeholder
            processing_time: 0,
        })
    }

    /// Analyze temporal patterns to detect replay attacks
    fn analyze_temporal_patterns(&self, audio_buffer: &AudioBuffer) -> Result<AntiSpoofingResult> {
        let samples = &audio_buffer.samples;
        
        // Calculate temporal variability
        let temporal_variability = self.calculate_temporal_variability(samples);
        
        // Check for suspicious patterns that might indicate replay
        let mut confidence: f32 = 1.0;
        let mut spoofing_type = None;

        // Very low temporal variability might indicate replay
        if temporal_variability < 0.01 {
            confidence = 0.2;
            spoofing_type = Some(SpoofingType::Replay);
        }

        // Check for digital artifacts
        if self.detect_digital_artifacts(samples) {
            confidence = confidence.min(0.3);
            if spoofing_type.is_none() {
                spoofing_type = Some(SpoofingType::Unknown);
            }
        }

        Ok(AntiSpoofingResult {
            is_live: confidence >= self.spoofing_threshold,
            confidence,
            spoofing_type,
            quality_score: 0.8, // Placeholder
            processing_time: 0,
        })
    }

    /// Calculate spectral flatness measure
    fn calculate_spectral_flatness(&self, samples: &[f32]) -> f32 {
        if samples.len() < 2 {
            return 0.0;
        }

        // Simple approximation using sample variance
        let mean = samples.iter().sum::<f32>() / samples.len() as f32;
        let variance = samples.iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f32>() / samples.len() as f32;
        
        // Normalize to 0-1 range
        (variance * 100.0).min(1.0)
    }

    /// Calculate zero crossing rate
    fn calculate_zero_crossing_rate(&self, samples: &[f32]) -> f32 {
        if samples.len() < 2 {
            return 0.0;
        }

        let mut zero_crossings = 0;
        for i in 1..samples.len() {
            if (samples[i] >= 0.0) != (samples[i-1] >= 0.0) {
                zero_crossings += 1;
            }
        }

        zero_crossings as f32 / (samples.len() - 1) as f32
    }

    /// Calculate temporal variability of the signal
    fn calculate_temporal_variability(&self, samples: &[f32]) -> f32 {
        if samples.len() < 100 {
            return 0.0;
        }

        // Calculate RMS energy in sliding windows
        let window_size = 100;
        let mut energies = Vec::new();

        for window in samples.windows(window_size) {
            let rms = (window.iter().map(|x| x * x).sum::<f32>() / window_size as f32).sqrt();
            energies.push(rms);
        }

        if energies.len() < 2 {
            return 0.0;
        }

        // Calculate variability of energy levels
        let mean_energy = energies.iter().sum::<f32>() / energies.len() as f32;
        let energy_variance = energies.iter()
            .map(|e| (e - mean_energy).powi(2))
            .sum::<f32>() / energies.len() as f32;

        energy_variance.sqrt()
    }

    /// Detect digital artifacts that might indicate processed audio
    fn detect_digital_artifacts(&self, samples: &[f32]) -> bool {
        // Check for suspicious quantization patterns
        let unique_values: std::collections::HashSet<_> = samples.iter()
            .map(|x| (x * 32768.0) as i32)
            .collect();
        
        // If too few unique values, might be heavily quantized/processed
        unique_values.len() < samples.len() / 100
    }

    /// Calculate overall quality score for the audio
    fn calculate_quality_score(&self, audio_buffer: &AudioBuffer) -> f32 {
        let samples = &audio_buffer.samples;
        
        // Simple quality metrics
        let dynamic_range = {
            let max_val = samples.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
            let min_val = samples.iter().fold(f32::INFINITY, |a, &b| a.min(b));
            max_val - min_val
        };

        let noise_floor = samples.iter()
            .map(|x| x.abs())
            .filter(|&x| x < 0.01)
            .count() as f32 / samples.len() as f32;

        // Combine metrics into quality score
        let quality = (dynamic_range + (1.0 - noise_floor)) / 2.0;
        quality.min(1.0).max(0.0)
    }

    /// Set the spoofing detection threshold
    pub fn set_threshold(&mut self, threshold: f32) {
        self.spoofing_threshold = threshold.clamp(0.0, 1.0);
    }

    /// Get the current spoofing detection threshold
    pub fn threshold(&self) -> f32 {
        self.spoofing_threshold
    }
}

impl Default for AntiSpoofingDetector {
    fn default() -> Self {
        Self {
            spoofing_threshold: 0.7,
            use_spectral_analysis: true,
            use_temporal_analysis: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_audio() -> AudioBuffer {
        let samples: Vec<f32> = (0..1600)
            .map(|i| (i as f32 * 0.001).sin())
            .collect();
        AudioBuffer::new(samples, 16000, 1)
    }

    #[tokio::test]
    async fn test_antispoofing_detector_creation() {
        let detector = AntiSpoofingDetector::new().await.unwrap();
        assert_eq!(detector.threshold(), 0.7);
    }

    #[tokio::test]
    async fn test_audio_analysis() {
        let detector = AntiSpoofingDetector::new().await.unwrap();
        let audio_buffer = create_test_audio();
        
        let result = detector.analyze(&audio_buffer).await.unwrap();
        assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
        assert!(result.quality_score >= 0.0 && result.quality_score <= 1.0);
    }

    #[test]
    fn test_zero_crossing_rate() {
        let detector = AntiSpoofingDetector::default();
        
        // Alternating signal should have high ZCR
        let alternating_samples = vec![1.0, -1.0, 1.0, -1.0, 1.0, -1.0];
        let zcr = detector.calculate_zero_crossing_rate(&alternating_samples);
        assert!(zcr > 0.5);
        
        // Constant signal should have zero ZCR
        let constant_samples = vec![1.0; 10];
        let zcr = detector.calculate_zero_crossing_rate(&constant_samples);
        assert_eq!(zcr, 0.0);
    }

    #[test]
    fn test_threshold_setting() {
        let mut detector = AntiSpoofingDetector::default();
        
        detector.set_threshold(0.5);
        assert_eq!(detector.threshold(), 0.5);
        
        // Test clamping
        detector.set_threshold(1.5);
        assert_eq!(detector.threshold(), 1.0);
        
        detector.set_threshold(-0.5);
        assert_eq!(detector.threshold(), 0.0);
    }
}