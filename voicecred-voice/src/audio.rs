//! Audio processing and quality assessment

use crate::error::{Result, VoiceProcessingError};
use hound::{WavReader, WavSpec};
use std::io::Cursor;

/// Audio buffer containing processed audio samples
#[derive(Debug, Clone)]
pub struct AudioBuffer {
    /// Audio samples (normalized to -1.0 to 1.0)
    pub samples: Vec<f32>,
    /// Sample rate in Hz
    pub sample_rate: u32,
    /// Number of channels
    pub channels: u16,
    /// Duration in seconds
    pub duration: f32,
}

impl AudioBuffer {
    /// Create a new audio buffer
    pub fn new(samples: Vec<f32>, sample_rate: u32, channels: u16) -> Self {
        let duration = samples.len() as f32 / (sample_rate as f32 * channels as f32);
        Self {
            samples,
            sample_rate,
            channels,
            duration,
        }
    }

    /// Get the number of samples
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// Check if the buffer is empty
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Convert to mono by averaging channels
    pub fn to_mono(&self) -> AudioBuffer {
        if self.channels == 1 {
            return self.clone();
        }

        let mono_samples: Vec<f32> = self
            .samples
            .chunks(self.channels as usize)
            .map(|chunk| chunk.iter().sum::<f32>() / chunk.len() as f32)
            .collect();

        AudioBuffer::new(mono_samples, self.sample_rate, 1)
    }

    /// Resample to target sample rate (simple linear interpolation)
    pub fn resample(&self, target_sample_rate: u32) -> Result<AudioBuffer> {
        if self.sample_rate == target_sample_rate {
            return Ok(self.clone());
        }

        let ratio = target_sample_rate as f32 / self.sample_rate as f32;
        let new_length = (self.samples.len() as f32 * ratio) as usize;
        let mut resampled = Vec::with_capacity(new_length);

        for i in 0..new_length {
            let src_index = i as f32 / ratio;
            let src_index_floor = src_index.floor() as usize;
            let src_index_ceil = src_index.ceil() as usize;

            if src_index_ceil >= self.samples.len() {
                resampled.push(self.samples[self.samples.len() - 1]);
            } else if src_index_floor == src_index_ceil {
                resampled.push(self.samples[src_index_floor]);
            } else {
                // Linear interpolation
                let frac = src_index - src_index_floor as f32;
                let sample = self.samples[src_index_floor] * (1.0 - frac)
                    + self.samples[src_index_ceil] * frac;
                resampled.push(sample);
            }
        }

        Ok(AudioBuffer::new(
            resampled,
            target_sample_rate,
            self.channels,
        ))
    }

    /// Normalize audio to [-1.0, 1.0] range
    pub fn normalize(&mut self) {
        let max_amplitude = self.samples.iter().map(|&x| x.abs()).fold(0.0f32, f32::max);

        if max_amplitude > 0.0 {
            let scale = 1.0 / max_amplitude;
            for sample in &mut self.samples {
                *sample *= scale;
            }
        }
    }

    /// Apply a simple high-pass filter to remove DC offset
    pub fn high_pass_filter(&mut self, cutoff_frequency: f32) {
        if self.samples.len() < 2 {
            return;
        }

        let rc = 1.0 / (2.0 * std::f32::consts::PI * cutoff_frequency);
        let dt = 1.0 / self.sample_rate as f32;
        let alpha = rc / (rc + dt);

        let mut prev_input = self.samples[0];
        let mut prev_output = 0.0;

        for sample in &mut self.samples {
            let output = alpha * (prev_output + *sample - prev_input);
            prev_input = *sample;
            prev_output = output;
            *sample = output;
        }
    }
}

/// Audio quality assessment result
#[derive(Debug, Clone)]
pub struct AudioQuality {
    /// Overall quality score (0.0 to 1.0)
    pub score: f32,
    /// Signal-to-noise ratio estimate
    pub snr_estimate: f32,
    /// Whether audio duration is sufficient
    pub sufficient_duration: bool,
    /// Whether sample rate is adequate
    pub adequate_sample_rate: bool,
    /// Clipping detection result
    pub has_clipping: bool,
}

/// Audio processor for preprocessing and quality assessment
#[derive(Debug)]
pub struct AudioProcessor {
    /// Target sample rate for processing
    target_sample_rate: u32,
    /// Minimum duration in seconds
    min_duration: f32,
    /// High-pass filter cutoff frequency
    highpass_cutoff: f32,
}

impl AudioProcessor {
    /// Create a new audio processor with default settings  
    pub fn new() -> Self {
        Self {
            target_sample_rate: 16000, // Standard for speech processing
            min_duration: 1.0,         // Minimum 1 second
            highpass_cutoff: 80.0,     // Remove low-frequency noise
        }
    }

    /// Create audio processor with custom settings
    pub fn with_settings(target_sample_rate: u32, min_duration: f32, highpass_cutoff: f32) -> Self {
        Self {
            target_sample_rate,
            min_duration,
            highpass_cutoff,
        }
    }

    /// Preprocess audio data (decode, resample, normalize)
    pub fn preprocess(&self, audio_data: Vec<u8>) -> Result<AudioBuffer> {
        // Try to decode as WAV first
        let audio_buffer = self
            .decode_wav(&audio_data)
            .or_else(|_| self.decode_mp3(&audio_data))?;

        // Convert to mono
        let mono_buffer = audio_buffer.to_mono();

        // Resample to target rate
        let mut resampled_buffer = mono_buffer.resample(self.target_sample_rate)?;

        // Apply high-pass filter
        resampled_buffer.high_pass_filter(self.highpass_cutoff);

        // Normalize
        resampled_buffer.normalize();

        Ok(resampled_buffer)
    }

    /// Assess audio quality
    pub fn assess_quality(&self, audio_buffer: &AudioBuffer) -> Result<AudioQuality> {
        let sufficient_duration = audio_buffer.duration >= self.min_duration;
        let adequate_sample_rate = audio_buffer.sample_rate >= 8000; // Minimum for speech

        // Simple SNR estimation based on signal variance
        let mean = audio_buffer.samples.iter().sum::<f32>() / audio_buffer.len() as f32;
        let variance = audio_buffer
            .samples
            .iter()
            .map(|&x| (x - mean).powi(2))
            .sum::<f32>()
            / audio_buffer.len() as f32;

        let signal_power = variance;
        let noise_floor = 0.001; // Assumed noise floor
        let snr_estimate = 10.0 * (signal_power / noise_floor).log10();

        // Detect clipping (samples at or near ±1.0)
        let clipping_threshold = 0.99;
        let has_clipping = audio_buffer
            .samples
            .iter()
            .any(|&x| x.abs() >= clipping_threshold);

        // Calculate overall quality score
        let mut score = 1.0;

        if !sufficient_duration {
            score *= 0.3;
        }

        if !adequate_sample_rate {
            score *= 0.5;
        }

        if has_clipping {
            score *= 0.7;
        }

        if snr_estimate < 10.0 {
            score *= (snr_estimate / 10.0).max(0.1);
        }

        Ok(AudioQuality {
            score,
            snr_estimate,
            sufficient_duration,
            adequate_sample_rate,
            has_clipping,
        })
    }

    /// Decode WAV audio data
    fn decode_wav(&self, audio_data: &[u8]) -> Result<AudioBuffer> {
        let cursor = Cursor::new(audio_data);
        let mut reader = WavReader::new(cursor)
            .map_err(|e| VoiceProcessingError::audio_format(format!("WAV decode error: {}", e)))?;

        let spec = reader.spec();
        let samples: Result<Vec<f32>> = match spec.bits_per_sample {
            16 => reader
                .samples::<i16>()
                .map(|s| {
                    s.map(|sample| sample as f32 / i16::MAX as f32)
                        .map_err(|e| {
                            VoiceProcessingError::audio_format(format!("Sample read error: {}", e))
                        })
                })
                .collect(),
            32 => reader
                .samples::<i32>()
                .map(|s| {
                    s.map(|sample| sample as f32 / i32::MAX as f32)
                        .map_err(|e| {
                            VoiceProcessingError::audio_format(format!("Sample read error: {}", e))
                        })
                })
                .collect(),
            _ => {
                return Err(VoiceProcessingError::audio_format(format!(
                    "Unsupported bits per sample: {}",
                    spec.bits_per_sample
                )));
            }
        };

        let samples = samples?;
        Ok(AudioBuffer::new(samples, spec.sample_rate, spec.channels))
    }

    /// Decode MP3 audio data (placeholder - would need external library)
    fn decode_mp3(&self, _audio_data: &[u8]) -> Result<AudioBuffer> {
        // For now, return an error since MP3 decoding requires additional dependencies
        Err(VoiceProcessingError::audio_format(
            "MP3 decoding not yet implemented. Please use WAV format.".to_string(),
        ))
    }
}

impl Default for AudioProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_audio_buffer() -> AudioBuffer {
        let samples = (0..1600).map(|i| (i as f32 * 0.001).sin()).collect();
        AudioBuffer::new(samples, 16000, 1)
    }

    #[test]
    fn test_audio_buffer_creation() {
        let buffer = create_test_audio_buffer();
        assert_eq!(buffer.len(), 1600);
        assert_eq!(buffer.sample_rate, 16000);
        assert_eq!(buffer.channels, 1);
        assert!((buffer.duration - 0.1).abs() < 0.001);
    }

    #[test]
    fn test_audio_normalization() {
        let mut buffer = AudioBuffer::new(vec![0.5, -0.3, 0.8, -1.2], 16000, 1);
        buffer.normalize();

        let max_amplitude = buffer
            .samples
            .iter()
            .map(|&x| x.abs())
            .fold(0.0f32, f32::max);
        assert!((max_amplitude - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_mono_conversion() {
        let stereo_samples = vec![0.5, -0.5, 0.3, -0.3, 0.8, -0.8];
        let stereo_buffer = AudioBuffer::new(stereo_samples, 16000, 2);
        let mono_buffer = stereo_buffer.to_mono();

        assert_eq!(mono_buffer.channels, 1);
        assert_eq!(mono_buffer.len(), 3);
        assert!((mono_buffer.samples[0] - 0.0).abs() < 1e-6); // (0.5 + -0.5) / 2
    }

    #[test]
    fn test_audio_quality_assessment() {
        let processor = AudioProcessor::new();
        let buffer = create_test_audio_buffer();
        let quality = processor.assess_quality(&buffer).unwrap();

        assert!(quality.score > 0.0);
        assert!(quality.sufficient_duration);
        assert!(quality.adequate_sample_rate);
        assert!(!quality.has_clipping);
    }

    #[test]
    fn test_resampling() {
        let buffer = create_test_audio_buffer();
        let resampled = buffer.resample(8000).unwrap();

        assert_eq!(resampled.sample_rate, 8000);
        assert_eq!(resampled.len(), 800); // Half the samples
    }
}
