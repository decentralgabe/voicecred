"""
SpeechBrain wrapper for voice embedding extraction.

This module provides a Python interface to SpeechBrain's ECAPA-TDNN model
for speaker verification, designed to be called from Rust via PyO3.
"""

import numpy as np
import torch
from speechbrain.inference.speaker import SpeakerRecognition
import threading
import tempfile
import os
from typing import List, Optional

# Set PyTorch to single-threaded mode for stability
torch.set_num_threads(1)

# Global model instance with thread safety
_model: Optional[SpeakerRecognition] = None
_model_lock = threading.RLock()

def initialize_model() -> None:
    """Initialize the SpeechBrain ECAPA-TDNN model."""
    global _model
    
    with _model_lock:
        # Check if model is already initialized to prevent memory leaks
        if _model is not None:
            print("SpeechBrain model already initialized, skipping")
            return
        
        try:
            print("Initializing SpeechBrain model...")
            _model = SpeakerRecognition.from_hparams(
                source="speechbrain/spkrec-ecapa-voxceleb",
                savedir="pretrained_models/spkrec-ecapa-voxceleb"
            )
            print("SpeechBrain model initialized successfully")
        except Exception as e:
            print(f"Failed to initialize SpeechBrain model: {e}")
            raise RuntimeError(f"Failed to initialize SpeechBrain model: {e}")

def extract_embedding(audio_samples: List[float], audio_sample_rate: int, use_dummy_embedding: bool = False) -> List[float]:
    """
    Extract voice embedding from audio samples using subprocess isolation.
    
    This function runs SpeechBrain in a separate Python process to prevent
    segfaults from crashing the main server process.
    
    Args:
        audio_samples: List of audio samples (normalized to [-1, 1])
        audio_sample_rate: Sample rate of the audio
        use_dummy_embedding: If True, skip subprocess and return dummy embedding
        
    Returns:
        List of 192 embedding values
        
    Raises:
        RuntimeError: If audio processing fails
    """
    global _model
    
    print(f"Processing audio: {len(audio_samples)} samples at {audio_sample_rate}Hz")
    
    # Use dummy embedding if requested for testing
    if use_dummy_embedding:
        print("Using dummy embedding for testing")
        import random
        random.seed(42)  # Deterministic for testing
        return [random.random() for _ in range(192)]
    
    # Validate audio data
    if len(audio_samples) == 0:
        raise RuntimeError("Empty audio data")
    if all(s == 0 for s in audio_samples):
        raise RuntimeError("Audio contains only silence")
    
    try:
        print("Using subprocess isolation for SpeechBrain processing...")
        
        # Import subprocess
        import subprocess
        import json
        import sys
        
        # Get the path to the subprocess script (ensure absolute path)
        current_dir = os.path.dirname(os.path.abspath(__file__))
        subprocess_script = os.path.join(current_dir, "speechbrain_subprocess.py")
        
        if not os.path.exists(subprocess_script):
            raise RuntimeError(f"Subprocess script not found: {subprocess_script}")
        
        # Prepare input data for subprocess (it will auto-initialize if needed)
        input_data = {
            "command": "process",
            "audio_samples": audio_samples,
            "sample_rate": audio_sample_rate
        }
        
        input_json = json.dumps(input_data)
        
        # Run subprocess with timeout
        print(f"Starting SpeechBrain subprocess: {subprocess_script}")
        
        # Use explicit Python path to avoid conflicts
        python_exe = "/Users/gabe.cohen/.pyenv/versions/3.12.8/bin/python3"
        if not os.path.exists(python_exe):
            python_exe = sys.executable  # Fallback
        
        print(f"Using Python executable: {python_exe}")
        print(f"sys.executable was: {sys.executable}")
        print(f"Subprocess script exists: {os.path.exists(subprocess_script)}")
        print(f"Current working directory: {os.getcwd()}")
        print(f"Subprocess script path: {subprocess_script}")
        
        # Ensure we have the absolute path and it's executable
        if not os.path.isfile(subprocess_script):
            raise RuntimeError(f"Subprocess script is not a file: {subprocess_script}")
        
        command = [python_exe, subprocess_script]
        print(f"Executing command: {' '.join(command)}")
        print(f"Command args: {command}")
        
        # Create clean environment to prevent conflicts
        clean_env = os.environ.copy()
        # Remove any server-related environment variables that might cause conflicts
        clean_env.pop('VOICECRED_SERVER_PORT', None)
        clean_env.pop('VOICECRED_API_PORT', None)
        # Remove any Rust-related paths that might interfere
        clean_env.pop('CARGO_MANIFEST_DIR', None)
        clean_env.pop('CARGO_PKG_NAME', None)
        # Ensure PATH doesn't include target/debug where server binary might be
        if 'PATH' in clean_env:
            path_dirs = clean_env['PATH'].split(':')
            filtered_dirs = [d for d in path_dirs if 'target/debug' not in d]
            clean_env['PATH'] = ':'.join(filtered_dirs)
        
        print(f"Clean environment PATH: {clean_env.get('PATH', 'NOT SET')[:100]}...")
        
        # Set working directory to the python directory to ensure isolation
        subprocess_cwd = os.path.dirname(subprocess_script)
        print(f"Setting subprocess working directory to: {subprocess_cwd}")
        
        process = subprocess.Popen(
            command,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            cwd=subprocess_cwd,  # Set working directory to python directory
            env=clean_env,  # Use clean environment
            preexec_fn=os.setsid if hasattr(os, 'setsid') else None  # Create new process group
        )
        
        # Send input and get output with timeout
        try:
            stdout, stderr = process.communicate(input=input_json, timeout=60)
        except subprocess.TimeoutExpired:
            process.kill()
            stdout, stderr = process.communicate()
            raise subprocess.TimeoutExpired(process.args, 60)
        
        if stderr.strip():
            print(f"Subprocess stderr: {stderr}")
        
        if process.returncode != 0:
            error_msg = stderr.strip() if stderr.strip() else stdout.strip() if stdout.strip() else "Unknown subprocess error"
            # Provide more context for debugging
            raise RuntimeError(f"Subprocess failed with return code {process.returncode}. Stderr: '{stderr}'. Stdout: '{stdout}'. Error: {error_msg}")
        
        # Parse output
        try:
            result = json.loads(stdout)
        except json.JSONDecodeError as e:
            raise RuntimeError(f"Failed to parse subprocess output: {e}. Output: {stdout}")
        
        if result.get("status") != "success":
            raise RuntimeError(f"Subprocess reported error: {result.get('message', 'Unknown error')}")
        
        embedding = result.get("embedding")
        if not embedding:
            raise RuntimeError("No embedding returned from subprocess")
        
        if len(embedding) != 192:
            raise RuntimeError(f"Unexpected embedding dimension: {len(embedding)}")
        
        print(f"Successfully extracted {len(embedding)}-dimensional embedding via subprocess")
        return embedding
        
    except subprocess.TimeoutExpired:
        print("Subprocess timed out - SpeechBrain processing took too long")
        raise RuntimeError("Audio processing timed out")
        
    except Exception as e:
        print(f"Subprocess processing failed: {e}")
        raise RuntimeError(f"Audio processing failed: {e}")

def get_model_info() -> dict:
    """
    Get information about the loaded model.
    
    Returns:
        Dictionary with model information
    """
    global _model
    
    with _model_lock:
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
    with _model_lock:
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