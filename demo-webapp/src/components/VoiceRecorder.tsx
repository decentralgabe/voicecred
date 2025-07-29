// Voice recording component with visual feedback

import { useEffect, useState, useRef } from 'react';
import { Mic, MicOff, Square, Play, Pause, Upload, FileAudio } from 'lucide-react';
import { useAudioRecorder } from '../hooks/useAudioRecorder';

interface VoiceRecorderProps {
  onRecordingComplete?: (audioBlob: Blob) => void;
  onCredentialCreate?: (audioBlob: Blob) => void;
  onRecordingStart?: () => void;
  onRecordingStop?: () => void;
  disabled?: boolean;
  maxDuration?: number;
  minDuration?: number;
  className?: string;
  mode?: 'create' | 'verify';
}

export default function VoiceRecorder({
  onRecordingComplete,
  onCredentialCreate,
  onRecordingStart,
  onRecordingStop,
  disabled = false,
  maxDuration = 30,
  minDuration = 3,
  className = '',
  mode = 'create',
}: VoiceRecorderProps) {
  const {
    state,
    recording,
    requestPermission,
    startRecording,
    stopRecording,
    clearRecording,
    getWaveformData,
  } = useAudioRecorder();

  const [recordingDuration, setRecordingDuration] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);
  const [audioElement, setAudioElement] = useState<HTMLAudioElement | null>(null);
  const [waveformData, setWaveformData] = useState<number[]>([]);
  const [uploadedFile, setUploadedFile] = useState<File | null>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);

  // Initialize audio element for playback
  useEffect(() => {
    if (recording) {
      const audio = new Audio(recording.audioUrl);
      audio.onended = () => setIsPlaying(false);
      audio.onpause = () => setIsPlaying(false);
      audio.onplay = () => setIsPlaying(true);
      setAudioElement(audio);
      
      return () => {
        audio.pause();
        setAudioElement(null);
      };
    }
  }, [recording]);

  // Recording duration timer
  useEffect(() => {
    let interval: number;
    
    if (state.isRecording) {
      interval = setInterval(() => {
        setRecordingDuration(prev => {
          const newDuration = prev + 0.1;
          if (newDuration >= maxDuration) {
            handleStopRecording();
          }
          return newDuration;
        });
      }, 100);
    } else {
      setRecordingDuration(0);
    }

    return () => {
      if (interval) clearInterval(interval);
    };
  }, [state.isRecording, maxDuration]);

  // Real-time waveform data
  useEffect(() => {
    let animationFrame: number;
    
    if (state.isRecording) {
      const updateWaveform = () => {
        const data = getWaveformData();
        setWaveformData(data);
        animationFrame = requestAnimationFrame(updateWaveform);
      };
      updateWaveform();
    } else {
      setWaveformData([]);
    }

    return () => {
      if (animationFrame) cancelAnimationFrame(animationFrame);
    };
  }, [state.isRecording, getWaveformData]);

  const handleStartRecording = async () => {
    if (!state.hasPermission) {
      const granted = await requestPermission();
      if (!granted) return;
    }
    
    clearRecording();
    await startRecording();
    onRecordingStart?.();
  };

  const handleStopRecording = async () => {
    const audioRecording = await stopRecording();
    if (audioRecording) {
      onRecordingComplete?.(audioRecording.blob);
    }
    onRecordingStop?.();
  };

  const handleCreateCredential = () => {
    if (recording && onCredentialCreate) {
      onCredentialCreate(recording.blob);
    } else if (uploadedFile && onCredentialCreate) {
      onCredentialCreate(uploadedFile);
    }
  };

  const handleFileUpload = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (file) {
      // Check if it's an audio file
      if (!file.type.startsWith('audio/')) {
        alert('Please select an audio file');
        return;
      }
      
      // Check file size (max 10MB)
      if (file.size > 10 * 1024 * 1024) {
        alert('File too large. Please select a file smaller than 10MB');
        return;
      }
      
      setUploadedFile(file);
      clearRecording(); // Clear any existing recording
      
      // Create audio element for playback
      const audio = new Audio(URL.createObjectURL(file));
      audio.onended = () => setIsPlaying(false);
      audio.onpause = () => setIsPlaying(false);
      audio.onplay = () => setIsPlaying(true);
      setAudioElement(audio);
      
      // Call onRecordingComplete with the file
      onRecordingComplete?.(file);
    }
  };

  const triggerFileUpload = () => {
    fileInputRef.current?.click();
  };

  const clearUploadedFile = () => {
    setUploadedFile(null);
    setAudioElement(null);
    if (fileInputRef.current) {
      fileInputRef.current.value = '';
    }
  };

  const isRecordingValid = recording && recording.duration >= minDuration;
  const isRecordingTooShort = recording && recording.duration < minDuration;
  const hasValidAudio = isRecordingValid || uploadedFile; // Uploaded files are assumed valid

  const handlePlayback = () => {
    if (!audioElement) return;
    
    if (isPlaying) {
      audioElement.pause();
    } else {
      audioElement.play();
    }
  };

  const formatDuration = (seconds: number) => {
    const mins = Math.floor(seconds / 60);
    const secs = (seconds % 60).toFixed(1);
    return `${mins}:${secs.padStart(4, '0')}`;
  };

  return (
    <div className={`bg-white dark:bg-gray-800 rounded-xl p-6 shadow-lg ${className}`}>
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <h3 className="text-lg font-semibold text-gray-900 dark:text-white">
          Voice Recorder
        </h3>
        {state.hasPermission && !uploadedFile && (
          <div className="text-sm text-green-600 dark:text-green-400">
            ✓ Microphone Ready
          </div>
        )}
        {uploadedFile && (
          <div className="text-sm text-blue-600 dark:text-blue-400">
            ✓ File Uploaded
          </div>
        )}
      </div>

      {/* File Upload Input */}
      <input
        ref={fileInputRef}
        type="file"
        accept="audio/*"
        onChange={handleFileUpload}
        className="hidden"
      />

      {/* Error Display */}
      {state.error && (
        <div className="mb-4 p-3 bg-red-100 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg">
          <p className="text-sm text-red-700 dark:text-red-400">{state.error}</p>
        </div>
      )}

      {/* Recording Controls */}
      <div className="flex items-center justify-center space-x-4 mb-6">
        {!state.isRecording && !recording && !uploadedFile ? (
          <div className="flex items-center space-x-4">
            <button
              onClick={handleStartRecording}
              disabled={disabled || state.isProcessing}
              className="flex items-center justify-center w-16 h-16 bg-red-500 hover:bg-red-600 disabled:bg-gray-400 text-white rounded-full transition-colors duration-200 disabled:cursor-not-allowed"
              title="Record Audio"
            >
              {state.isProcessing ? (
                <div className="animate-spin w-6 h-6 border-2 border-white border-t-transparent rounded-full" />
              ) : (
                <Mic className="w-8 h-8" />
              )}
            </button>
            <div className="text-gray-400 dark:text-gray-500 font-medium">OR</div>
            <button
              onClick={triggerFileUpload}
              disabled={disabled}
              className="flex items-center justify-center w-16 h-16 bg-blue-500 hover:bg-blue-600 disabled:bg-gray-400 text-white rounded-full transition-colors duration-200 disabled:cursor-not-allowed"
              title="Upload Audio File"
            >
              <Upload className="w-8 h-8" />
            </button>
          </div>
        ) : state.isRecording ? (
          <button
            onClick={handleStopRecording}
            disabled={state.isProcessing}
            className="flex items-center justify-center w-16 h-16 bg-gray-500 hover:bg-gray-600 text-white rounded-full transition-colors duration-200 recording-pulse"
          >
            <Square className="w-8 h-8" />
          </button>
        ) : (
          <div className="flex items-center space-x-2">
            <button
              onClick={handlePlayback}
              className="flex items-center justify-center w-12 h-12 bg-blue-500 hover:bg-blue-600 text-white rounded-full transition-colors duration-200"
              title="Play/Pause"
            >
              {isPlaying ? <Pause className="w-6 h-6" /> : <Play className="w-6 h-6" />}
            </button>
            <button
              onClick={recording ? handleStartRecording : triggerFileUpload}
              disabled={disabled || state.isProcessing}
              className="flex items-center justify-center w-12 h-12 bg-red-500 hover:bg-red-600 disabled:bg-gray-400 text-white rounded-full transition-colors duration-200"
              title={recording ? "Record New" : "Upload New File"}
            >
              {recording ? <Mic className="w-6 h-6" /> : <Upload className="w-6 h-6" />}
            </button>
            {(recording || uploadedFile) && (
              <button
                onClick={recording ? clearRecording : clearUploadedFile}
                className="flex items-center justify-center w-12 h-12 bg-gray-500 hover:bg-gray-600 text-white rounded-full transition-colors duration-200"
                title="Clear"
              >
                <MicOff className="w-6 h-6" />
              </button>
            )}
          </div>
        )}
      </div>

      {/* Recording Duration */}
      {(state.isRecording || recording) && (
        <div className="text-center mb-4">
          <div className="text-2xl font-mono text-gray-900 dark:text-white">
            {state.isRecording ? formatDuration(recordingDuration) : formatDuration(recording?.duration || 0)}
          </div>
          {state.isRecording && (
            <div className="text-sm text-gray-500 dark:text-gray-400">
              Max: {formatDuration(maxDuration)}
            </div>
          )}
        </div>
      )}

      {/* Audio Visualization */}
      <div className="h-20 bg-gray-100 dark:bg-gray-700 rounded-lg flex items-center justify-center overflow-hidden">
        {state.isRecording ? (
          <div className="flex items-center justify-center space-x-1 w-full h-full px-4">
            {/* Real-time waveform */}
            {waveformData.slice(0, 64).map((amplitude, index) => (
              <div
                key={index}
                className="bg-voice-500 rounded-full transition-all duration-75"
                style={{
                  height: `${Math.max(2, Math.abs(amplitude) * 60)}px`,
                  width: '3px',
                  opacity: 0.7 + state.audioLevel * 0.3,
                }}
              />
            ))}
            {/* Audio level indicator */}
            <div className="ml-4 flex items-center">
              <div className="w-2 h-2 bg-red-500 rounded-full animate-pulse" />
              <span className="ml-2 text-sm text-gray-600 dark:text-gray-300">
                Level: {Math.round(state.audioLevel * 100)}%
              </span>
            </div>
          </div>
        ) : recording ? (
          <div className="flex items-center justify-center space-x-2">
            <div className="w-4 h-4 bg-green-500 rounded-full" />
            <span className="text-sm text-gray-600 dark:text-gray-300">
              Recording ready ({recording.duration.toFixed(1)}s)
            </span>
          </div>
        ) : uploadedFile ? (
          <div className="flex items-center justify-center space-x-2">
            <FileAudio className="w-6 h-6 text-blue-500" />
            <div className="text-center">
              <div className="text-sm text-gray-600 dark:text-gray-300 font-medium">
                {uploadedFile.name}
              </div>
              <div className="text-xs text-gray-500 dark:text-gray-400">
                {(uploadedFile.size / 1024 / 1024).toFixed(1)} MB
              </div>
            </div>
          </div>
        ) : (
          <div className="text-gray-400 dark:text-gray-500 text-center">
            <div className="flex items-center justify-center space-x-4 mb-2">
              <Mic className="w-6 h-6" />
              <span className="text-sm">OR</span>
              <Upload className="w-6 h-6" />
            </div>
            <div className="text-sm">Record or upload audio file</div>
          </div>
        )}
      </div>

      {/* Recording Quality Feedback */}
      {recording && (
        <div className="mt-4">
          {isRecordingTooShort ? (
            <div className="p-3 bg-yellow-100 dark:bg-yellow-900/20 border border-yellow-200 dark:border-yellow-800 rounded-lg">
              <p className="text-sm text-yellow-700 dark:text-yellow-400">
                Recording too short! Please record at least {minDuration} seconds for credential creation.
                Current: {recording.duration.toFixed(1)}s
              </p>
            </div>
          ) : isRecordingValid ? (
            <div className="p-3 bg-green-100 dark:bg-green-900/20 border border-green-200 dark:border-green-800 rounded-lg">
              <p className="text-sm text-green-700 dark:text-green-400">
                ✓ Recording meets minimum requirements ({recording.duration.toFixed(1)}s)
              </p>
            </div>
          ) : null}
        </div>
      )}

      {/* Create Credential Button */}
      {(recording || uploadedFile) && onCredentialCreate && (
        <div className="mt-4">
          <button
            onClick={handleCreateCredential}
            disabled={!hasValidAudio || disabled}
            className="w-full py-3 px-4 bg-voice-500 hover:bg-voice-600 disabled:bg-gray-400 text-white rounded-lg font-medium transition-colors disabled:cursor-not-allowed"
          >
            {uploadedFile 
              ? mode === 'verify' ? 'Verify Against Existing Credential' : 'Create Voice Credential from File'
              : !isRecordingValid 
                ? `Record ${(minDuration - (recording?.duration || 0)).toFixed(1)} more seconds`
                : mode === 'verify' ? 'Verify Against Existing Credential' : 'Create Voice Credential'
            }
          </button>
        </div>
      )}

      {/* Instructions */}
      <div className="mt-4 text-center text-sm text-gray-500 dark:text-gray-400">
        {!state.hasPermission && !uploadedFile ? (
          'Click the microphone to grant permission or upload an audio file'
        ) : state.isRecording ? (
          <div>
            <div className="font-medium text-gray-700 dark:text-gray-200">Speak clearly into your microphone</div>
            <div className="mt-1">Read the complete challenge text • Speak naturally • Minimum 5 seconds needed</div>
          </div>
        ) : recording ? (
          isRecordingValid 
            ? 'Recording ready! You can play it back or create your credential.'
            : `Record at least ${minDuration} seconds to create a credential.`
        ) : uploadedFile ? (
          <div>
            <div className="font-medium text-gray-700 dark:text-gray-200">Audio file uploaded successfully</div>
            <div className="mt-1">You can play it back or create your credential • Supported: WAV, MP3, M4A, etc.</div>
          </div>
        ) : (
          <div>
            <div className="font-medium text-gray-700 dark:text-gray-200">Record your voice or upload an audio file</div>
            <div className="mt-1">Record: 5+ seconds minimum • Upload: Any audio format • Clear speech recommended</div>
          </div>
        )}
      </div>
    </div>
  );
}