// Voice recording component with visual feedback

import { useEffect, useState } from 'react';
import { Mic, MicOff, Square, Play, Pause } from 'lucide-react';
import { useAudioRecorder } from '../hooks/useAudioRecorder';

interface VoiceRecorderProps {
  onRecordingComplete: (audioBlob: Blob) => void;
  onRecordingStart?: () => void;
  onRecordingStop?: () => void;
  disabled?: boolean;
  maxDuration?: number;
  className?: string;
}

export default function VoiceRecorder({
  onRecordingComplete,
  onRecordingStart,
  onRecordingStop,
  disabled = false,
  maxDuration = 30,
  className = '',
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
      onRecordingComplete(audioRecording.blob);
    }
    onRecordingStop?.();
  };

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
        {state.hasPermission && (
          <div className="text-sm text-green-600 dark:text-green-400">
            ✓ Microphone Ready
          </div>
        )}
      </div>

      {/* Error Display */}
      {state.error && (
        <div className="mb-4 p-3 bg-red-100 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg">
          <p className="text-sm text-red-700 dark:text-red-400">{state.error}</p>
        </div>
      )}

      {/* Recording Controls */}
      <div className="flex items-center justify-center space-x-4 mb-6">
        {!state.isRecording && !recording ? (
          <button
            onClick={handleStartRecording}
            disabled={disabled || state.isProcessing}
            className="flex items-center justify-center w-16 h-16 bg-red-500 hover:bg-red-600 disabled:bg-gray-400 text-white rounded-full transition-colors duration-200 disabled:cursor-not-allowed"
          >
            {state.isProcessing ? (
              <div className="animate-spin w-6 h-6 border-2 border-white border-t-transparent rounded-full" />
            ) : (
              <Mic className="w-8 h-8" />
            )}
          </button>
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
            >
              {isPlaying ? <Pause className="w-6 h-6" /> : <Play className="w-6 h-6" />}
            </button>
            <button
              onClick={handleStartRecording}
              disabled={disabled || state.isProcessing}
              className="flex items-center justify-center w-12 h-12 bg-red-500 hover:bg-red-600 disabled:bg-gray-400 text-white rounded-full transition-colors duration-200"
            >
              <Mic className="w-6 h-6" />
            </button>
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
        ) : (
          <div className="text-gray-400 dark:text-gray-500">
            <MicOff className="w-8 h-8 mx-auto mb-2" />
            <div className="text-sm">Click to start recording</div>
          </div>
        )}
      </div>

      {/* Instructions */}
      <div className="mt-4 text-center text-sm text-gray-500 dark:text-gray-400">
        {!state.hasPermission ? (
          'Click the microphone to grant permission'
        ) : state.isRecording ? (
          'Speak clearly into your microphone'
        ) : recording ? (
          'Recording captured! You can play it back or record again.'
        ) : (
          'Ready to record your voice'
        )}
      </div>
    </div>
  );
}