//! SpeechBrain integration via PyO3
//!
//! This module provides real SpeechBrain ECAPA-TDNN model integration
//! for extracting voice embeddings from audio data.

use crate::audio::AudioBuffer;
use crate::error::{Result, VoiceProcessingError};
use pyo3::prelude::*;
use pyo3::types::PyList;

/// SpeechBrain wrapper for voice processing
#[derive(Debug)]
pub struct SpeechBrainWrapper {
    /// Model version identifier
    model_version: String,
    /// Whether the model is loaded
    is_loaded: bool,
    /// Python module reference
    python_module: Option<PyObject>,
}

impl SpeechBrainWrapper {
    /// Create a new SpeechBrain wrapper
    pub fn new() -> Self {
        Self {
            model_version: "speechbrain/spkrec-ecapa-voxceleb".to_string(),
            is_loaded: false,
            python_module: None,
        }
    }

    /// Initialize SpeechBrain with the ECAPA-TDNN model
    /// For subprocess-based processing, we skip direct initialization
    pub async fn initialize(&mut self) -> Result<()> {
        let result = Python::with_gil(|py| -> PyResult<()> {
            // Import our Python module
            let sys = py.import("sys")?;
            let path: &PyList = sys.getattr("path")?.downcast()?;

            // Add the python directory to Python path
            let python_dir = std::env::current_dir()
                .map_err(|e| {
                    pyo3::PyErr::new::<pyo3::exceptions::PyIOError, _>(format!(
                        "Failed to get current dir: {}",
                        e
                    ))
                })?
                .join("voicecred-voice/python");

            path.insert(0, python_dir.to_string_lossy().as_ref())?;

            // Import our speechbrain wrapper (but don't initialize the model directly)
            let module = py.import("speechbrain_wrapper")?;

            // Store module reference for subprocess-based processing
            self.python_module = Some(module.into());
            self.is_loaded = true; // Mark as loaded since we can use subprocess

            Ok(())
        });

        result.map_err(|e: PyErr| VoiceProcessingError::Python(e))
    }

    /// Extract voice embedding from audio buffer using subprocess isolation
    pub async fn extract_embedding(&self, audio_buffer: &AudioBuffer) -> Result<Vec<f32>> {
        if !self.is_loaded {
            return Err(VoiceProcessingError::model_loading(
                "SpeechBrain model not initialized".to_string(),
            ));
        }

        let python_module = self.python_module.as_ref().ok_or_else(|| {
            VoiceProcessingError::internal("Python module not loaded".to_string())
        })?;

        let result = Python::with_gil(|py| -> PyResult<Vec<f32>> {
            let module = python_module.as_ref(py);

            // Convert audio samples to Python list
            let audio_list = PyList::new(py, &audio_buffer.samples);
            let sample_rate = audio_buffer.sample_rate;

            // Call the extract_embedding function which uses subprocess isolation
            let use_dummy = false; // Use real SpeechBrain processing via subprocess
            let result = module.call_method1("extract_embedding", (audio_list, sample_rate, use_dummy))?;

            // Convert result back to Vec<f32>
            let embedding_list: &PyList = result.downcast()?;
            let mut embedding = Vec::with_capacity(192);

            for item in embedding_list.iter() {
                let value: f32 = item.extract()?;
                embedding.push(value);
            }

            if embedding.len() != 192 {
                return Err(pyo3::PyErr::new::<pyo3::exceptions::PyValueError, _>(
                    format!(
                        "Expected 192-dimensional embedding, got {}",
                        embedding.len()
                    ),
                ));
            }

            Ok(embedding)
        });

        result.map_err(|e: PyErr| VoiceProcessingError::Python(e))
    }

    /// Get the model version string
    pub fn model_version(&self) -> &str {
        &self.model_version
    }

    /// Check if the model is loaded and ready
    pub fn is_ready(&self) -> bool {
        self.is_loaded && self.python_module.is_some()
    }

    /// Calculate speaker similarity between two embeddings
    pub fn calculate_similarity(&self, embedding1: &[f32], embedding2: &[f32]) -> Result<f32> {
        if embedding1.len() != embedding2.len() {
            return Err(VoiceProcessingError::internal(
                "Embedding dimensions do not match".to_string(),
            ));
        }

        if embedding1.len() != 192 {
            return Err(VoiceProcessingError::internal(format!(
                "Expected 192-dimensional embeddings, got {}",
                embedding1.len()
            )));
        }

        // Use Python implementation for consistency
        if let Some(python_module) = &self.python_module {
            let result = Python::with_gil(|py| -> PyResult<f32> {
                let module = python_module.as_ref(py);

                // Convert embeddings to Python lists
                let emb1_list = PyList::new(py, embedding1);
                let emb2_list = PyList::new(py, embedding2);

                // Call the calculate_similarity function
                let result = module.call_method1("calculate_similarity", (emb1_list, emb2_list))?;
                let similarity: f32 = result.extract()?;

                Ok(similarity)
            });

            result.map_err(|e: PyErr| VoiceProcessingError::Python(e))
        } else {
            // Fallback to Rust implementation
            let dot_product: f32 = embedding1
                .iter()
                .zip(embedding2.iter())
                .map(|(a, b)| a * b)
                .sum();

            let norm1: f32 = embedding1.iter().map(|x| x * x).sum::<f32>().sqrt();
            let norm2: f32 = embedding2.iter().map(|x| x * x).sum::<f32>().sqrt();

            if norm1 == 0.0 || norm2 == 0.0 {
                return Err(VoiceProcessingError::internal(
                    "Zero-norm embedding vector".to_string(),
                ));
            }

            Ok(dot_product / (norm1 * norm2))
        }
    }
}

impl Default for SpeechBrainWrapper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_speechbrain_wrapper_creation() {
        let wrapper = SpeechBrainWrapper::new();
        assert!(!wrapper.is_ready());
        assert_eq!(wrapper.model_version(), "speechbrain/spkrec-ecapa-voxceleb");
    }

    #[test]
    fn test_similarity_calculation() {
        let wrapper = SpeechBrainWrapper::new();

        // Test identical embeddings
        let embedding1 = vec![1.0; 192];
        let embedding2 = vec![1.0; 192];
        let similarity = wrapper
            .calculate_similarity(&embedding1, &embedding2)
            .unwrap();
        assert!((similarity - 1.0).abs() < 1e-6);

        // Test orthogonal embeddings
        let mut embedding3 = vec![0.0; 192];
        embedding3[0] = 1.0;
        let mut embedding4 = vec![0.0; 192];
        embedding4[1] = 1.0;
        let similarity = wrapper
            .calculate_similarity(&embedding3, &embedding4)
            .unwrap();
        assert!(similarity.abs() < 1e-6);
    }

    #[test]
    fn test_dimension_validation() {
        let wrapper = SpeechBrainWrapper::new();

        let embedding1 = vec![1.0; 100]; // Wrong dimension
        let embedding2 = vec![1.0; 192];

        assert!(wrapper
            .calculate_similarity(&embedding1, &embedding2)
            .is_err());
    }
}
