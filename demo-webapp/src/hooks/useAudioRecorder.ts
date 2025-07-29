// React hook for audio recording functionality

import { useState, useCallback, useRef, useEffect } from 'react';
import { AudioRecorder, convertToWav, DEFAULT_AUDIO_CONFIG } from '../services/audio';
import type { RecordingState, AudioRecording } from '../types/app';

export function useAudioRecorder() {
  const [state, setState] = useState<RecordingState>({
    isRecording: false,
    isProcessing: false,
    hasPermission: false,
    audioLevel: 0,
  });

  const [recording, setRecording] = useState<AudioRecording | null>(null);
  const recorderRef = useRef<AudioRecorder | null>(null);
  const animationFrameRef = useRef<number | undefined>(undefined);

  // Initialize recorder
  useEffect(() => {
    recorderRef.current = new AudioRecorder(DEFAULT_AUDIO_CONFIG);
    
    return () => {
      if (animationFrameRef.current) {
        cancelAnimationFrame(animationFrameRef.current);
      }
      recorderRef.current = null;
    };
  }, []);

  // Request microphone permission
  const requestPermission = useCallback(async () => {
    if (!recorderRef.current) return false;

    setState(prev => ({ ...prev, isProcessing: true, error: undefined }));
    
    try {
      const hasPermission = await recorderRef.current.requestPermission();
      setState(prev => ({ 
        ...prev, 
        hasPermission, 
        isProcessing: false,
        error: hasPermission ? undefined : 'Microphone permission denied'
      }));
      return hasPermission;
    } catch (error) {
      setState(prev => ({ 
        ...prev, 
        hasPermission: false, 
        isProcessing: false,
        error: error instanceof Error ? error.message : 'Permission request failed'
      }));
      return false;
    }
  }, []);

  // Start recording
  const startRecording = useCallback(async () => {
    if (!recorderRef.current || state.isRecording) return;

    // Clear previous recording
    setRecording(null);

    setState(prev => ({ ...prev, isProcessing: true, error: undefined }));

    try {
      await recorderRef.current.startRecording();
      setState(prev => ({ 
        ...prev, 
        isRecording: true, 
        isProcessing: false 
      }));

      // Start audio level monitoring
      const updateAudioLevel = () => {
        if (recorderRef.current && recorderRef.current.isCurrentlyRecording()) {
          const level = recorderRef.current.getAudioLevel();
          setState(prev => ({ ...prev, audioLevel: level }));
          animationFrameRef.current = requestAnimationFrame(updateAudioLevel);
        }
      };
      updateAudioLevel();

    } catch (error) {
      setState(prev => ({ 
        ...prev, 
        isRecording: false, 
        isProcessing: false,
        error: error instanceof Error ? error.message : 'Failed to start recording'
      }));
    }
  }, [state.isRecording]);

  // Stop recording
  const stopRecording = useCallback(async () => {
    if (!recorderRef.current || !state.isRecording) return null;

    setState(prev => ({ 
      ...prev, 
      isRecording: false, 
      isProcessing: true,
      audioLevel: 0 
    }));

    // Cancel audio level monitoring
    if (animationFrameRef.current) {
      cancelAnimationFrame(animationFrameRef.current);
    }

    try {
      const audioBlob = await recorderRef.current.stopRecording();
      
      // Convert to WAV format for backend compatibility
      const wavBlob = await convertToWav(audioBlob);
      
      // Calculate duration (approximate)
      const duration = wavBlob.size / (DEFAULT_AUDIO_CONFIG.sampleRate * 2); // 16-bit = 2 bytes per sample
      
      // Create audio URL for playback
      const audioUrl = URL.createObjectURL(wavBlob);

      const audioRecording: AudioRecording = {
        blob: wavBlob,
        duration,
        audioUrl,
      };

      setRecording(audioRecording);
      setState(prev => ({ ...prev, isProcessing: false }));
      
      return audioRecording;

    } catch (error) {
      setState(prev => ({ 
        ...prev, 
        isProcessing: false,
        error: error instanceof Error ? error.message : 'Failed to stop recording'
      }));
      return null;
    }
  }, [state.isRecording]);

  // Clear current recording
  const clearRecording = useCallback(() => {
    if (recording?.audioUrl) {
      URL.revokeObjectURL(recording.audioUrl);
    }
    setRecording(null);
  }, [recording]);

  // Get real-time waveform data
  const getWaveformData = useCallback(() => {
    if (!recorderRef.current || !state.isRecording) return [];
    return recorderRef.current.getWaveformData();
  }, [state.isRecording]);

  return {
    // State
    state,
    recording,
    
    // Actions
    requestPermission,
    startRecording,
    stopRecording,
    clearRecording,
    
    // Utilities
    getWaveformData,
  };
}