// API type definitions matching the VoiceCred Rust backend

export interface Challenge {
  id: string;
  text: string;
  expiresAt: string;
  entropy?: number;
  language?: string;
}

export interface ChallengeResponse {
  challenge: Challenge;
}

export interface CredentialIssueRequest {
  audio: File;
  challenge_id: string;
  user_id?: string;
}

export interface CredentialIssueResponse {
  credential: string; // JWT token
  metadata: {
    processingTime: string;
    audioQuality: string;
    templateVersion: string;
    confidence?: number;
  };
}

export interface CredentialVerifyRequest {
  audio: File;
  credential: string;
  challenge_id: string;
}

export interface CredentialVerifyResponse {
  verified: boolean;
  confidence: number;
  details: {
    voiceMatch: boolean;
    credentialValid: boolean;
    challengeValid: boolean;
    processingTime: string;
  };
  metadata: {
    similarityScore: number;
    threshold: number;
    audioQuality: string;
    modelVersion?: string;
    embeddingDimensions?: number;
  };
}

export interface HealthResponse {
  status: string;
  version: string;
  speechbrain_status?: {
    model_loaded: boolean;
    model_version: string;
    embedding_dimensions: number;
  };
}

export interface ApiError {
  error: string;
  details?: string;
  status: number;
}