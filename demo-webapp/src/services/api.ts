// API service for VoiceCred backend communication

import type {
  Challenge,
  ChallengeResponse,
  CredentialIssueResponse,
  CredentialVerifyResponse,
  HealthResponse,
  ApiError
} from '../types/api';

const API_BASE_URL = '/api/v1';

class ApiService {
  private async handleResponse<T>(response: Response): Promise<T> {
    if (!response.ok) {
      const errorData = await response.json().catch(() => ({}));
      throw {
        error: errorData.error || `HTTP ${response.status}`,
        details: errorData.details || response.statusText,
        status: response.status
      } as ApiError;
    }
    return response.json();
  }

  async checkHealth(): Promise<HealthResponse> {
    const response = await fetch(`${API_BASE_URL}/health`);
    return this.handleResponse<HealthResponse>(response);
  }

  async generateChallenge(): Promise<Challenge> {
    const response = await fetch(`${API_BASE_URL}/challenges/generate`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
    });
    
    const data = await this.handleResponse<ChallengeResponse>(response);
    return data.challenge;
  }

  async issueCredential(
    audioBlob: Blob,
    challengeId: string,
    userId?: string
  ): Promise<CredentialIssueResponse> {
    const formData = new FormData();
    
    // Convert blob to File with proper WAV extension
    const audioFile = new File([audioBlob], 'recording.wav', { 
      type: 'audio/wav' 
    });
    
    formData.append('audio', audioFile);
    formData.append('challenge_id', challengeId);
    if (userId) {
      formData.append('user_id', userId);
    }

    const response = await fetch(`${API_BASE_URL}/credentials/issue`, {
      method: 'POST',
      body: formData,
    });

    return this.handleResponse<CredentialIssueResponse>(response);
  }

  async verifyCredential(
    audioBlob: Blob,
    credential: string,
    challengeId: string
  ): Promise<CredentialVerifyResponse> {
    const formData = new FormData();
    
    const audioFile = new File([audioBlob], 'verification.wav', { 
      type: 'audio/wav' 
    });
    
    formData.append('audio', audioFile);
    formData.append('credential', credential);
    formData.append('challenge_id', challengeId);

    const response = await fetch(`${API_BASE_URL}/credentials/verify`, {
      method: 'POST',
      body: formData,
    });

    return this.handleResponse<CredentialVerifyResponse>(response);
  }

  // Helper method to decode JWT payload (client-side only for display)
  decodeJWT(jwt: string) {
    try {
      const parts = jwt.split('.');
      if (parts.length !== 3) {
        throw new Error('Invalid JWT format');
      }
      
      const payload = parts[1];
      const decoded = JSON.parse(atob(payload));
      return decoded;
    } catch (error) {
      console.error('Failed to decode JWT:', error);
      return null;
    }
  }
}

export const apiService = new ApiService();
export default apiService;