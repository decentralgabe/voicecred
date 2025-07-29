#!/usr/bin/env python3
"""
Direct test of the voice processing functionality.
"""

import sys
import os
import tempfile
import wave
import numpy as np

# Add the voice processing directory to Python path
voice_dir = os.path.join(os.getcwd(), "voicecred-voice", "python")
sys.path.insert(0, voice_dir)

print(f"Voice processing directory: {voice_dir}")
print(f"Directory exists: {os.path.exists(voice_dir)}")

try:
    import speechbrain_wrapper
    print("✅ Successfully imported speechbrain_wrapper")
except ImportError as e:
    print(f"❌ Failed to import speechbrain_wrapper: {e}")
    sys.exit(1)

def create_test_audio():
    """Create test audio file."""
    sample_rate = 16000
    duration = 3.0
    t = np.linspace(0, duration, int(sample_rate * duration))
    
    # Create speech-like audio with multiple frequencies
    audio = (
        0.3 * np.sin(2 * np.pi * 440 * t) +    
        0.2 * np.sin(2 * np.pi * 880 * t) +    
        0.1 * np.sin(2 * np.pi * 220 * t) +    
        0.1 * np.random.normal(0, 0.05, len(t))
    )
    
    audio = np.clip(audio, -1, 1)
    return audio.tolist(), sample_rate

def test_direct_processing():
    """Test voice processing directly."""
    print("\n=== Testing Direct Voice Processing ===")
    
    # Create test audio
    audio_samples, sample_rate = create_test_audio()
    print(f"Created {len(audio_samples)} audio samples at {sample_rate}Hz")
    
    try:
        # Test embedding extraction
        print("Calling extract_embedding...")
        embedding = speechbrain_wrapper.extract_embedding(audio_samples, sample_rate, use_dummy_embedding=False)
        
        print(f"✅ SUCCESS: Got {len(embedding)}-dimensional embedding")
        print(f"First 5 values: {embedding[:5]}")
        
        # Test similarity calculation
        similarity = speechbrain_wrapper.calculate_similarity(embedding, embedding)
        print(f"Self-similarity: {similarity}")
        
        if abs(similarity - 1.0) < 0.01:
            print("✅ Similarity calculation correct")
            return True
        else:
            print(f"❌ Similarity calculation incorrect: expected ~1.0, got {similarity}")
            return False
            
    except Exception as e:
        print(f"❌ FAILED: {e}")
        import traceback
        traceback.print_exc()
        return False

if __name__ == "__main__":
    success = test_direct_processing()
    if success:
        print("\n🎉 All tests passed!")
    else:
        print("\n💥 Tests failed!")
        sys.exit(1)