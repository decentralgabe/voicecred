"""
SpeechBrain wrapper for voice embedding extraction.

This module provides a Python interface to SpeechBrain's ECAPA-TDNN model
for speaker verification, designed to be called from Rust via PyO3.
"""

import numpy as np
import torch
from speechbrain.inference.speaker import SpeakerRecognition
import tempfile
import os
from typing import List, Optional

# Global model instance
_model: Optional[SpeakerRecognition] = None

def initialize_model() -> None:
    """Initialize the SpeechBrain ECAPA-TDNN model."""
    global _model
    
    try:
        _model = SpeakerRecognition.from_hparams(
            source="speechbrain/spkrec-ecapa-voxceleb",
            savedir="pretrained_models/spkrec-ecapa-voxceleb"
        )
        print("SpeechBrain model initialized successfully")
    except Exception as e:
        raise RuntimeError(f"Failed to initialize SpeechBrain model: {e}")

def extract_embedding(audio_samples: List[float], sample_rate: int) -> List[float]:
    """
    Extract voice embedding from audio samples.
    
    Args:
        audio_samples: List of audio samples (normalized to [-1, 1])
        sample_rate: Sample rate of the audio
        
    Returns:
        List of 192 embedding values
        
    Raises:
        RuntimeError: If model is not initialized or extraction fails
    """
    global _model
    
    if _model is None:
        raise RuntimeError("Model not initialized. Call initialize_model() first.")
    
    try:
        # Convert to numpy array and ensure correct shape
        audio_array = np.array(audio_samples, dtype=np.float32)
        
        # SpeechBrain expects audio as [batch, time] tensor
        audio_tensor = torch.tensor(audio_array).unsqueeze(0)
        
        # Create temporary file for SpeechBrain processing
        # (SpeechBrain's inference API expects file paths)
        with tempfile.NamedTemporaryFile(suffix='.wav', delete=False) as temp_file:
            temp_path = temp_file.name
            
        try:
            # Save audio to temporary WAV file
            import soundfile as sf
            sf.write(temp_path, audio_array, sample_rate)
            
            # Extract embedding using SpeechBrain
            embeddings = _model.encode_batch(audio_tensor)
            
            # Convert to list and return
            embedding_list = embeddings.squeeze().tolist()
            
            # Ensure we have exactly 192 dimensions
            if len(embedding_list) != 192:
                raise RuntimeError(f"Unexpected embedding dimension: {len(embedding_list)}")
                
            return embedding_list
            
        finally:
            # Clean up temporary file
            try:
                os.unlink(temp_path)
            except:
                pass  # Ignore cleanup errors
                
    except Exception as e:
        raise RuntimeError(f"Embedding extraction failed: {e}")

def get_model_info() -> dict:
    """
    Get information about the loaded model.
    
    Returns:
        Dictionary with model information
    """
    global _model
    
    if _model is None:
        return {"initialized": False}
    
    return {
        "initialized": True,
        "model_name": "speechbrain/spkrec-ecapa-voxceleb",
        "embedding_dim": 192,
        "expected_sample_rate": 16000
    }

def calculate_similarity(embedding1: List[float], embedding2: List[float]) -> float:
    """
    Calculate cosine similarity between two embeddings.
    
    Args:
        embedding1: First embedding vector
        embedding2: Second embedding vector
        
    Returns:
        Cosine similarity score (-1 to 1)
        
    Raises:
        ValueError: If embeddings have different dimensions
    """
    if len(embedding1) != len(embedding2):
        raise ValueError("Embeddings must have the same dimension")
    
    # Convert to numpy arrays
    vec1 = np.array(embedding1, dtype=np.float32)
    vec2 = np.array(embedding2, dtype=np.float32)
    
    # Calculate cosine similarity
    dot_product = np.dot(vec1, vec2)
    norm1 = np.linalg.norm(vec1)
    norm2 = np.linalg.norm(vec2)
    
    if norm1 == 0 or norm2 == 0:
        return 0.0
    
    return float(dot_product / (norm1 * norm2))

def is_model_ready() -> bool:
    """Check if the model is initialized and ready."""
    return _model is not None

# Test function for development
if __name__ == "__main__":
    print("Testing SpeechBrain wrapper...")
    
    # Initialize model
    initialize_model()
    
    # Create dummy audio (1 second of sine wave at 440 Hz)
    sample_rate = 16000
    duration = 1.0
    t = np.linspace(0, duration, int(sample_rate * duration))
    dummy_audio = 0.3 * np.sin(2 * np.pi * 440 * t)
    
    # Extract embedding
    embedding = extract_embedding(dummy_audio.tolist(), sample_rate)
    print(f"Extracted embedding with {len(embedding)} dimensions")
    print(f"First 5 values: {embedding[:5]}")
    
    # Test similarity (should be 1.0 for identical embeddings)
    similarity = calculate_similarity(embedding, embedding)
    print(f"Self-similarity: {similarity}")
    
    print("Test completed successfully!")