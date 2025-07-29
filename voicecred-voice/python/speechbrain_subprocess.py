#!/usr/bin/env python3
"""
Standalone SpeechBrain processor for voice embedding extraction.

This script runs in a separate process to isolate SpeechBrain from the main server,
preventing segfaults from crashing the main application.
"""

import sys
import json
import numpy as np
import torch
import tempfile
import os
from typing import List, Dict, Any
from speechbrain.inference.speaker import SpeakerRecognition

# Set PyTorch to single-threaded mode for stability
torch.set_num_threads(1)
torch.set_num_interop_threads(1)

# Global model instance
_model = None

def initialize_speechbrain() -> Dict[str, Any]:
    """Initialize the SpeechBrain ECAPA-TDNN model."""
    global _model
    
    try:
        print("Initializing SpeechBrain model in subprocess...", file=sys.stderr)
        _model = SpeakerRecognition.from_hparams(
            source="speechbrain/spkrec-ecapa-voxceleb",
            savedir="pretrained_models/spkrec-ecapa-voxceleb"
        )
        print("SpeechBrain model initialized successfully", file=sys.stderr)
        return {"status": "success", "message": "Model initialized"}
    except Exception as e:
        print(f"Failed to initialize SpeechBrain: {e}", file=sys.stderr)
        return {"status": "error", "message": str(e)}

def process_audio(audio_samples: List[float], sample_rate: int) -> Dict[str, Any]:
    """Process audio samples and extract embedding."""
    global _model
    
    if _model is None:
        return {"status": "error", "message": "Model not initialized"}
    
    try:
        print(f"Processing {len(audio_samples)} samples at {sample_rate}Hz", file=sys.stderr)
        
        # Convert to numpy array
        audio_array = np.array(audio_samples, dtype=np.float32)
        
        # Validate audio
        if len(audio_array) == 0:
            return {"status": "error", "message": "Empty audio data"}
        if np.all(audio_array == 0):
            return {"status": "error", "message": "Audio contains only silence"}
        
        # Create temporary WAV file
        temp_path = None
        try:
            with tempfile.NamedTemporaryFile(suffix='.wav', delete=False) as temp_file:
                temp_path = temp_file.name
            
            # Write audio using soundfile
            import soundfile as sf
            sf.write(temp_path, audio_array, sample_rate)
            print(f"Wrote audio to temp file: {temp_path}", file=sys.stderr)
            
            # Process with SpeechBrain
            with torch.no_grad():
                print("Reading audio file back...", file=sys.stderr)
                file_audio, file_sr = sf.read(temp_path)
                
                if len(file_audio) == 0:
                    return {"status": "error", "message": "Empty audio file"}
                
                file_tensor = torch.tensor(file_audio, dtype=torch.float32, device='cpu').unsqueeze(0)
                print(f"File tensor shape: {file_tensor.shape}", file=sys.stderr)
                
                # Set model to eval mode
                if hasattr(_model, 'eval'):
                    _model.eval()
                
                print("Calling encode_batch...", file=sys.stderr)
                embeddings = _model.encode_batch(file_tensor)
                print("encode_batch completed successfully!", file=sys.stderr)
                
                # Convert to Python list
                embedding_list = embeddings.squeeze().detach().cpu().numpy().tolist()
                
                if len(embedding_list) != 192:
                    return {"status": "error", "message": f"Unexpected embedding dimension: {len(embedding_list)}"}
                
                print(f"Successfully extracted {len(embedding_list)}-dimensional embedding", file=sys.stderr)
                
                return {
                    "status": "success", 
                    "embedding": embedding_list,
                    "dimensions": len(embedding_list)
                }
                
        finally:
            # Clean up temp file
            if temp_path and os.path.exists(temp_path):
                try:
                    os.unlink(temp_path)
                    print(f"Cleaned up temp file: {temp_path}", file=sys.stderr)
                except Exception as cleanup_e:
                    print(f"Warning: failed to clean up temp file: {cleanup_e}", file=sys.stderr)
        
    except Exception as e:
        print(f"Error processing audio: {e}", file=sys.stderr)
        return {"status": "error", "message": str(e)}

def main():
    """Main function to handle JSON input/output."""
    try:
        # Read input from stdin
        input_data = sys.stdin.read()
        request = json.loads(input_data)
        
        command = request.get("command")
        
        if command == "initialize":
            result = initialize_speechbrain()
        elif command == "process":
            # Auto-initialize model if not already loaded
            if _model is None:
                print("Model not initialized, initializing now...", file=sys.stderr)
                init_result = initialize_speechbrain()
                if init_result["status"] != "success":
                    result = init_result
                else:
                    audio_samples = request.get("audio_samples", [])
                    sample_rate = request.get("sample_rate", 16000)
                    result = process_audio(audio_samples, sample_rate)
            else:
                audio_samples = request.get("audio_samples", [])
                sample_rate = request.get("sample_rate", 16000)
                result = process_audio(audio_samples, sample_rate)
        else:
            result = {"status": "error", "message": f"Unknown command: {command}"}
        
        # Output result as JSON
        print(json.dumps(result))
        
    except Exception as e:
        error_result = {"status": "error", "message": str(e)}
        print(json.dumps(error_result))
        sys.exit(1)

if __name__ == "__main__":
    main()