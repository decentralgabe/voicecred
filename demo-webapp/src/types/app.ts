// Application-specific types

export interface VoiceCredential {
  id: string;
  jwt: string;
  challenge: Challenge;
  issuedAt: Date;
  metadata: {
    confidence: number;
    audioQuality: string;
    processingTime: string;
  };
  // Decoded JWT claims
  claims?: {
    iss: string;
    sub?: string;
    voice_template: string;
    challenge_id: string;
    confidence: number;
    exp?: number;
  };
}

export interface Challenge {
  id: string;
  text: string;
  createdAt: Date;
  expiresAt: Date;
  entropy?: number;
}

export interface VerificationAttempt {
  id: string;
  credentialId: string;
  challenge: Challenge;
  timestamp: Date;
  result: {
    verified: boolean;
    confidence: number;
    similarityScore: number;
    processingTime: string;
  };
  audioQuality: string;
}

export interface AudioRecording {
  blob: Blob;
  duration: number;
  audioUrl: string;
  waveformData?: number[];
}

export interface RecordingState {
  isRecording: boolean;
  isProcessing: boolean;
  hasPermission: boolean;
  error?: string;
  audioLevel: number;
}

export interface VoiceSession {
  credentials: VoiceCredential[];
  verificationHistory: VerificationAttempt[];
  currentChallenge?: Challenge;
  sessionId: string;
  startedAt: Date;
}

export interface ModelStatus {
  isLoaded: boolean;
  modelVersion: string;
  embeddingDimensions: number;
  isHealthy: boolean;
  lastChecked: Date;
}