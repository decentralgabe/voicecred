#!/usr/bin/env python3
"""
Test script to debug the SpeechBrain subprocess isolation issue.
"""

import subprocess
import json
import sys
import os

def test_subprocess():
    """Test the SpeechBrain subprocess directly."""
    
    # Get the path to the subprocess script
    current_dir = os.path.dirname(os.path.abspath(__file__))
    subprocess_script = os.path.join(current_dir, "voicecred-voice/python/speechbrain_subprocess.py")
    
    print(f"Testing subprocess script: {subprocess_script}")
    print(f"Script exists: {os.path.exists(subprocess_script)}")
    
    if not os.path.exists(subprocess_script):
        print("ERROR: Subprocess script not found!")
        return False
    
    # Test initialization first
    print("\n=== Testing initialization ===")
    init_data = {
        "command": "initialize"
    }
    
    init_json = json.dumps(init_data)
    print(f"Sending: {init_json}")
    
    try:
        process = subprocess.Popen(
            [sys.executable, subprocess_script],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True
        )
        
        stdout, stderr = process.communicate(input=init_json, timeout=30)
        
        print(f"Return code: {process.returncode}")
        print(f"Stdout: {stdout}")
        print(f"Stderr: {stderr}")
        
        if process.returncode != 0:
            print("FAILED: Initialization failed")
            return False
            
        # Parse result
        try:
            result = json.loads(stdout)
            print(f"Parsed result: {result}")
            
            if result.get("status") != "success":
                print(f"FAILED: Initialization reported error: {result.get('message')}")
                return False
                
        except json.JSONDecodeError as e:
            print(f"FAILED: Could not parse JSON output: {e}")
            return False
    
    except Exception as e:
        print(f"FAILED: Exception during initialization test: {e}")
        return False
    
    # Test processing
    print("\n=== Testing audio processing ===")
    
    # Create simple sine wave audio data
    import numpy as np
    sample_rate = 16000
    duration = 2.0  # 2 seconds
    t = np.linspace(0, duration, int(sample_rate * duration))
    audio_samples = (0.3 * np.sin(2 * np.pi * 440 * t)).tolist()
    
    process_data = {
        "command": "process",
        "audio_samples": audio_samples,
        "sample_rate": sample_rate
    }
    
    process_json = json.dumps(process_data)
    print(f"Sending audio data: {len(audio_samples)} samples at {sample_rate}Hz")
    
    try:
        process = subprocess.Popen(
            [sys.executable, subprocess_script],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True
        )
        
        stdout, stderr = process.communicate(input=process_json, timeout=120)
        
        print(f"Return code: {process.returncode}")
        print(f"Stdout: {stdout}")
        print(f"Stderr: {stderr}")
        
        if process.returncode != 0:
            print("FAILED: Processing failed")
            return False
            
        # Parse result
        try:
            result = json.loads(stdout)
            print(f"Parsed result status: {result.get('status')}")
            
            if result.get("status") != "success":
                print(f"FAILED: Processing reported error: {result.get('message')}")
                return False
                
            embedding = result.get("embedding")
            if embedding and len(embedding) == 192:
                print(f"SUCCESS: Got {len(embedding)}-dimensional embedding")
                print(f"First 5 values: {embedding[:5]}")
                return True
            else:
                print(f"FAILED: Invalid embedding: {len(embedding) if embedding else 0} dimensions")
                return False
                
        except json.JSONDecodeError as e:
            print(f"FAILED: Could not parse JSON output: {e}")
            return False
    
    except Exception as e:
        print(f"FAILED: Exception during processing test: {e}")
        return False

if __name__ == "__main__":
    print("=== SpeechBrain Subprocess Test ===")
    success = test_subprocess()
    
    if success:
        print("\n✅ All tests passed!")
    else:
        print("\n❌ Tests failed!")
        sys.exit(1)