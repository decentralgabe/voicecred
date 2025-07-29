#!/usr/bin/env python3
"""
Test credential creation API endpoint.
"""

import requests
import numpy as np
import wave
import tempfile
import os
import json

def create_test_audio(duration=3.0, sample_rate=16000):
    """Create a test audio file with mixed tones."""
    t = np.linspace(0, duration, int(sample_rate * duration))
    
    # Mix of different frequencies to simulate speech-like patterns
    audio = (
        0.3 * np.sin(2 * np.pi * 440 * t) +    # A4
        0.2 * np.sin(2 * np.pi * 880 * t) +    # A5  
        0.1 * np.sin(2 * np.pi * 220 * t) +    # A3
        0.1 * np.random.normal(0, 0.05, len(t)) # Some noise
    )
    
    # Normalize to 16-bit range
    audio = np.clip(audio, -1, 1)
    audio_16bit = (audio * 32767).astype(np.int16)
    
    return audio_16bit, sample_rate

def test_credential_creation():
    """Test the credential creation API endpoint."""
    
    print("=== Testing Credential Creation API ===")
    
    # Create test audio
    print("Creating test audio...")
    audio_data, sample_rate = create_test_audio()
    
    # Write to temporary WAV file
    with tempfile.NamedTemporaryFile(suffix='.wav', delete=False) as temp_file:
        temp_path = temp_file.name
    
    try:
        with wave.open(temp_path, 'wb') as wav_file:
            wav_file.setnchannels(1)  # Mono
            wav_file.setsampwidth(2)  # 16-bit
            wav_file.setframerate(sample_rate)
            wav_file.writeframes(audio_data.tobytes())
        
        print(f"Test audio written to: {temp_path}")
        print(f"Audio duration: {len(audio_data) / sample_rate:.1f} seconds")
        
        # Test credential creation API
        url = "http://localhost:8080/api/v1/credentials/issue"
        
        with open(temp_path, 'rb') as audio_file:
            files = {
                'audio': ('test.wav', audio_file, 'audio/wav')
            }
            
            data = {
                'challenge_text': 'The quick brown fox jumps over the lazy dog. This is a test phrase for voice verification.'
            }
            
            print(f"Sending request to: {url}")
            print(f"Challenge text: {data['challenge_text']}")
            
            response = requests.post(url, files=files, data=data, timeout=120)
            
            print(f"Response status: {response.status_code}")
            print(f"Response headers: {dict(response.headers)}")
            
            if response.status_code == 200:
                result = response.json()
                print("✅ SUCCESS: Credential created!")
                print(f"Credential ID: {result.get('credential_id', 'N/A')}")
                print(f"Voice template dimensions: {len(result.get('voice_template', []))}")
                print(f"JWT token length: {len(result.get('jwt_token', ''))}")
                return True
            else:
                print("❌ FAILED: Credential creation failed")
                print(f"Response body: {response.text}")
                return False
    
    finally:
        # Clean up temp file
        if os.path.exists(temp_path):
            os.unlink(temp_path)
            print(f"Cleaned up temp file: {temp_path}")

if __name__ == "__main__":
    success = test_credential_creation()
    if not success:
        exit(1)