// Main VoiceCred Demo Application

import { useState, useEffect } from 'react';
import { Mic, Shield, TrendingUp, CheckCircle } from 'lucide-react';
import { v4 as uuidv4 } from 'uuid';

// Components
import VoiceRecorder from './components/VoiceRecorder';
import ChallengeDisplay from './components/ChallengeDisplay';
// import CredentialCard from './components/CredentialCard';
import ModelStatus from './components/ModelStatus';

// Services
import { apiService } from './services/api';

// Types
import type { VoiceCredential, Challenge, VoiceSession, ModelStatus as ModelStatusType } from './types/app';

type AppState = 'landing' | 'register' | 'register-success' | 'verify' | 'analytics';

export default function App() {
  // App state
  const [currentState, setCurrentState] = useState<AppState>('landing');
  const [session, setSession] = useState<VoiceSession | null>(null);
  const [modelStatus, setModelStatus] = useState<ModelStatusType | null>(null);
  
  // Registration state
  const [registrationChallenge, setRegistrationChallenge] = useState<Challenge | null>(null);
  const [isGeneratingChallenge, setIsGeneratingChallenge] = useState(false);
  const [isIssuingCredential, setIsIssuingCredential] = useState(false);
  
  // Verification state  
  const [verificationChallenge, setVerificationChallenge] = useState<Challenge | null>(null);
  const [selectedCredential, setSelectedCredential] = useState<VoiceCredential | null>(null);
  const [isVerifying, setIsVerifying] = useState(false);
  const [verificationResult, setVerificationResult] = useState<any>(null);

  // Initialize session
  useEffect(() => {
    const newSession: VoiceSession = {
      credentials: [],
      verificationHistory: [],
      sessionId: uuidv4(),
      startedAt: new Date(),
    };
    setSession(newSession);
  }, []);

  // Generate challenge for registration
  const generateRegistrationChallenge = async () => {
    setIsGeneratingChallenge(true);
    try {
      const challenge = await apiService.generateChallenge();
      const appChallenge: Challenge = {
        id: challenge.id,
        text: challenge.text,
        createdAt: new Date(),
        expiresAt: new Date(challenge.expiresAt),
        entropy: challenge.entropy,
      };
      setRegistrationChallenge(appChallenge);
    } catch (error) {
      console.error('Failed to generate challenge:', error);
      // TODO: Show error toast
    } finally {
      setIsGeneratingChallenge(false);
    }
  };

  // Generate challenge for verification
  const generateVerificationChallenge = async () => {
    setIsGeneratingChallenge(true);
    try {
      const challenge = await apiService.generateChallenge();
      const appChallenge: Challenge = {
        id: challenge.id,
        text: challenge.text,
        createdAt: new Date(),
        expiresAt: new Date(challenge.expiresAt),
        entropy: challenge.entropy,
      };
      setVerificationChallenge(appChallenge);
    } catch (error) {
      console.error('Failed to generate challenge:', error);
    } finally {
      setIsGeneratingChallenge(false);
    }
  };

  // Handle credential issuance
  const handleCredentialIssuance = async (audioBlob: Blob) => {
    if (!registrationChallenge || !session) return;

    setIsIssuingCredential(true);
    try {
      const response = await apiService.issueCredential(
        audioBlob,
        registrationChallenge.id
      );

      // Decode JWT claims for display
      const claims = apiService.decodeJWT(response.credential);

      const credential: VoiceCredential = {
        id: uuidv4(),
        jwt: response.credential,
        challenge: registrationChallenge,
        issuedAt: new Date(),
        metadata: {
          confidence: response.metadata.confidence || claims?.confidence || 0,
          audioQuality: response.metadata.audioQuality,
          processingTime: response.metadata.processingTime,
        },
        claims,
      };

      // Update session
      setSession(prev => prev ? {
        ...prev,
        credentials: [...prev.credentials, credential],
      } : null);

      // Reset registration state
      setRegistrationChallenge(null);
      
      // Move to success state
      setCurrentState('register-success');

    } catch (error) {
      console.error('Failed to issue credential:', error);
      
      // Show error to user instead of silent failure
      let errorMessage = 'Failed to create credential';
      if (error && typeof error === 'object' && 'error' in error) {
        errorMessage = (error as any).error || errorMessage;
      } else if (error instanceof Error) {
        errorMessage = error.message;
      }
      
      alert(`Error: ${errorMessage}\n\nPlease check the browser console for more details.`);
      
    } finally {
      setIsIssuingCredential(false);
    }
  };

  // Handle voice verification
  const handleVoiceVerification = async (audioBlob: Blob) => {
    if (!verificationChallenge || !selectedCredential || !session) return;

    setIsVerifying(true);
    setVerificationResult(null);
    
    try {
      const response = await apiService.verifyCredential(
        audioBlob,
        selectedCredential.jwt,
        verificationChallenge.id
      );

      setVerificationResult(response);

      // Create verification attempt record
      const attempt = {
        id: uuidv4(),
        credentialId: selectedCredential.id,
        challenge: verificationChallenge,
        timestamp: new Date(),
        result: {
          verified: response.verified,
          confidence: response.confidence,
          similarityScore: response.metadata.similarityScore,
          processingTime: response.details.processingTime,
        },
        audioQuality: response.metadata.audioQuality,
      };

      // Update session
      setSession(prev => prev ? {
        ...prev,
        verificationHistory: [...prev.verificationHistory, attempt],
      } : null);

      // Stay on verify page to show results inline - DON'T navigate to results page

    } catch (error) {
      console.error('Failed to verify credential:', error);
      
      // Show error to user instead of silent failure
      let errorMessage = 'Failed to verify credential';
      if (error && typeof error === 'object' && 'error' in error) {
        errorMessage = (error as any).error || errorMessage;
      } else if (error instanceof Error) {
        errorMessage = error.message;
      }
      
      alert(`Error: ${errorMessage}\n\nPlease check the browser console for more details.`);
      
    } finally {
      setIsVerifying(false);
    }
  };

  // Start registration flow
  const startRegistration = () => {
    setCurrentState('register');
    generateRegistrationChallenge();
  };

  // Start verification flow
  const startVerification = () => {
    setCurrentState('verify');
    setVerificationResult(null); // Clear any previous results
    if (session?.credentials.length && !selectedCredential) {
      setSelectedCredential(session.credentials[0]);
    }
    generateVerificationChallenge();
  };

  // Landing page
  if (currentState === 'landing') {
    return (
      <div className="min-h-screen bg-gradient-to-br from-blue-50 to-voice-50 dark:from-gray-900 dark:to-gray-800">
        <div className="container mx-auto px-4 py-8">
          {/* Header */}
          <div className="text-center mb-12">
            <div className="flex items-center justify-center mb-6">
              <div className="p-4 bg-blue-500 rounded-full">
                <Mic className="w-12 h-12 text-white" />
              </div>
            </div>
            <h1 className="text-4xl font-bold text-gray-900 dark:text-white mb-4">
              VoiceCred Demo
            </h1>
            <p className="text-lg text-gray-600 dark:text-gray-300 max-w-2xl mx-auto">
              Experience voice biometric authentication powered by SpeechBrain ECAPA-TDNN neural networks.
              Register your voice, get issued a verifiable credential, and test voice verification.
            </p>
          </div>

          {/* Model Status */}
          <div className="max-w-md mx-auto mb-8">
            <ModelStatus
              onStatusChange={setModelStatus}
              autoRefresh={true}
            />
          </div>

          {/* Main Actions */}
          <div className="max-w-4xl mx-auto">
            <div className="grid md:grid-cols-2 gap-6 mb-8">
              {/* Register Voice */}
              <div className="bg-white dark:bg-gray-800 rounded-xl p-6 shadow-lg">
                <div className="flex items-center mb-4">
                  <div className="p-2 bg-voice-100 dark:bg-voice-900/20 rounded-lg mr-3">
                    <Shield className="w-6 h-6 text-voice-600 dark:text-voice-400" />
                  </div>
                  <h2 className="text-xl font-semibold text-gray-900 dark:text-white">
                    Register Voice
                  </h2>
                </div>
                <p className="text-gray-600 dark:text-gray-300 mb-4">
                  Create a voice biometric credential by reading challenge text and generating 
                  a 192-dimensional neural network embedding.
                </p>
                <button
                  onClick={startRegistration}
                  disabled={!modelStatus?.isLoaded}
                  className="w-full py-3 px-4 bg-voice-500 hover:bg-voice-600 disabled:bg-gray-400 text-white rounded-lg font-medium transition-colors disabled:cursor-not-allowed"
                >
                  {!modelStatus?.isLoaded ? 'Waiting for Model...' : 'Start Registration'}
                </button>
              </div>

              {/* Verify Voice */}
              <div className="bg-white dark:bg-gray-800 rounded-xl p-6 shadow-lg">
                <div className="flex items-center mb-4">
                  <div className="p-2 bg-blue-100 dark:bg-blue-900/20 rounded-lg mr-3">
                    <CheckCircle className="w-6 h-6 text-blue-600 dark:text-blue-400" />
                  </div>
                  <h2 className="text-xl font-semibold text-gray-900 dark:text-white">
                    Verify Voice
                  </h2>
                </div>
                <p className="text-gray-600 dark:text-gray-300 mb-4">
                  Test voice verification with your registered credentials. See confidence scores,
                  similarity metrics, and neural network analysis.
                </p>
                <button
                  onClick={startVerification}
                  disabled={!session?.credentials.length || !modelStatus?.isLoaded}
                  className="w-full py-3 px-4 bg-blue-500 hover:bg-blue-600 disabled:bg-gray-400 text-white rounded-lg font-medium transition-colors disabled:cursor-not-allowed"
                >
                  {!session?.credentials.length 
                    ? 'Register Voice First' 
                    : !modelStatus?.isLoaded 
                      ? 'Waiting for Model...'
                      : `Verify (${session.credentials.length} credential${session.credentials.length !== 1 ? 's' : ''})`
                  }
                </button>
              </div>
            </div>

            {/* Features */}
            <div className="grid md:grid-cols-3 gap-6">
              <div className="text-center">
                <div className="p-3 bg-blue-100 dark:bg-blue-900/20 rounded-full w-fit mx-auto mb-3">
                  <Mic className="w-6 h-6 text-blue-600 dark:text-blue-400" />
                </div>
                <h3 className="font-semibold text-gray-900 dark:text-white mb-2">
                  Real Neural Networks
                </h3>
                <p className="text-sm text-gray-600 dark:text-gray-300">
                  Powered by SpeechBrain ECAPA-TDNN models with 192-dimensional embeddings
                </p>
              </div>

              <div className="text-center">
                <div className="p-3 bg-voice-100 dark:bg-voice-900/20 rounded-full w-fit mx-auto mb-3">
                  <Shield className="w-6 h-6 text-voice-600 dark:text-voice-400" />
                </div>
                <h3 className="font-semibold text-gray-900 dark:text-white mb-2">
                  Secure Credentials
                </h3>
                <p className="text-sm text-gray-600 dark:text-gray-300">
                  JWT tokens with EdDSA signatures and non-reversible voice templates
                </p>
              </div>

              <div className="text-center">
                <div className="p-3 bg-purple-100 dark:bg-purple-900/20 rounded-full w-fit mx-auto mb-3">
                  <TrendingUp className="w-6 h-6 text-purple-600 dark:text-purple-400" />
                </div>
                <h3 className="font-semibold text-gray-900 dark:text-white mb-2">
                  Real-time Analysis
                </h3>
                <p className="text-sm text-gray-600 dark:text-gray-300">
                  Live confidence scores, similarity metrics, and audio quality assessment
                </p>
              </div>
            </div>
          </div>
        </div>
      </div>
    );
  }

  // Registration flow
  if (currentState === 'register') {
    return (
      <div className="min-h-screen bg-gradient-to-br from-voice-50 to-blue-50 dark:from-gray-900 dark:to-gray-800">
        <div className="container mx-auto px-4 py-8">
          {/* Header */}
          <div className="flex items-center justify-between mb-8">
            <div>
              <h1 className="text-3xl font-bold text-gray-900 dark:text-white">
                Voice Registration
              </h1>
              <p className="text-gray-600 dark:text-gray-300">
                Register your voice to create a biometric credential
              </p>
            </div>
            <div className="flex items-center space-x-4">
              <ModelStatus onStatusChange={setModelStatus} className="w-64" />
              <button
                onClick={() => setCurrentState('landing')}
                className="px-4 py-2 text-gray-600 dark:text-gray-300 hover:text-gray-800 dark:hover:text-white"
              >
                Back to Home
              </button>
            </div>
          </div>

          {/* Registration Steps */}
          <div className="max-w-4xl mx-auto">
            <div className="grid lg:grid-cols-2 gap-8">
              {/* Challenge */}
              <div>
                <ChallengeDisplay
                  challenge={registrationChallenge}
                  isLoading={isGeneratingChallenge}
                  onRefresh={generateRegistrationChallenge}
                />
              </div>

              {/* Voice Recorder */}
              <div>
                <VoiceRecorder
                  onCredentialCreate={handleCredentialIssuance}
                  disabled={!registrationChallenge || isIssuingCredential}
                  minDuration={5}
                  maxDuration={30}
                />
                
                {isIssuingCredential && (
                  <div className="mt-4 p-4 bg-blue-50 dark:bg-blue-900/20 rounded-lg">
                    <div className="flex items-center space-x-2">
                      <div className="animate-spin w-5 h-5 border-2 border-blue-500 border-t-transparent rounded-full" />
                      <span className="text-blue-700 dark:text-blue-300">
                        Processing voice with neural networks...
                      </span>
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>
        </div>
      </div>
    );
  }

  // Registration success state
  if (currentState === 'register-success') {
    const latestCredential = session?.credentials[session.credentials.length - 1];
    
    return (
      <div className="min-h-screen bg-gradient-to-br from-green-50 to-voice-50 dark:from-gray-900 dark:to-gray-800">
        <div className="container mx-auto px-4 py-8">
          {/* Header */}
          <div className="text-center mb-8">
            <div className="flex items-center justify-center mb-4">
              <div className="p-4 bg-green-500 rounded-full">
                <CheckCircle className="w-12 h-12 text-white" />
              </div>
            </div>
            <h1 className="text-3xl font-bold text-gray-900 dark:text-white mb-2">
              Voice Credential Created!
            </h1>
            <p className="text-gray-600 dark:text-gray-300">
              Your voice has been successfully registered and a credential has been issued.
            </p>
          </div>

          {/* Credential Details */}
          {latestCredential && (
            <div className="max-w-2xl mx-auto mb-8">
              <div className="bg-white dark:bg-gray-800 rounded-xl p-6 shadow-lg">
                <h2 className="text-xl font-semibold text-gray-900 dark:text-white mb-4">
                  Credential Details
                </h2>
                
                <div className="space-y-3">
                  <div className="flex justify-between items-center py-2 border-b border-gray-200 dark:border-gray-700">
                    <span className="text-gray-600 dark:text-gray-300">Confidence Score</span>
                    <span className="font-medium text-gray-900 dark:text-white">
                      {(latestCredential.metadata.confidence * 100).toFixed(1)}%
                    </span>
                  </div>
                  
                  <div className="flex justify-between items-center py-2 border-b border-gray-200 dark:border-gray-700">
                    <span className="text-gray-600 dark:text-gray-300">Processing Time</span>
                    <span className="font-medium text-gray-900 dark:text-white">
                      {latestCredential.metadata.processingTime}ms
                    </span>
                  </div>
                  
                  <div className="flex justify-between items-center py-2 border-b border-gray-200 dark:border-gray-700">
                    <span className="text-gray-600 dark:text-gray-300">Issued At</span>
                    <span className="font-medium text-gray-900 dark:text-white">
                      {latestCredential.issuedAt.toLocaleString()}
                    </span>
                  </div>
                  
                  <div className="flex justify-between items-center py-2">
                    <span className="text-gray-600 dark:text-gray-300">Credential ID</span>
                    <span className="font-mono text-sm text-gray-500 dark:text-gray-400">
                      {latestCredential.id.slice(0, 8)}...
                    </span>
                  </div>
                </div>
              </div>
            </div>
          )}

          {/* Actions */}
          <div className="max-w-md mx-auto space-y-4">
            <button
              onClick={startVerification}
              disabled={!modelStatus?.isLoaded}
              className="w-full py-3 px-4 bg-blue-500 hover:bg-blue-600 disabled:bg-gray-400 text-white rounded-lg font-medium transition-colors disabled:cursor-not-allowed"
            >
              Test Voice Verification
            </button>
            
            <button
              onClick={() => setCurrentState('landing')}
              className="w-full py-3 px-4 bg-gray-500 hover:bg-gray-600 text-white rounded-lg font-medium transition-colors"
            >
              Back to Home
            </button>
          </div>
        </div>
      </div>
    );
  }

  // Verification flow
  if (currentState === 'verify') {
    return (
      <div className="min-h-screen bg-gradient-to-br from-blue-50 to-voice-50 dark:from-gray-900 dark:to-gray-800">
        <div className="container mx-auto px-4 py-8">
          {/* Header */}
          <div className="flex items-center justify-between mb-8">
            <div>
              <h1 className="text-3xl font-bold text-gray-900 dark:text-white">
                Voice Verification
              </h1>
              <p className="text-gray-600 dark:text-gray-300">
                Verify your identity using your registered voice credential
              </p>
            </div>
            <div className="flex items-center space-x-4">
              <ModelStatus onStatusChange={setModelStatus} className="w-64" />
              <button
                onClick={() => setCurrentState('landing')}
                className="px-4 py-2 text-gray-600 dark:text-gray-300 hover:text-gray-800 dark:hover:text-white"
              >
                Back to Home
              </button>
            </div>
          </div>

          {/* Credential Selection */}
          {session?.credentials && session.credentials.length > 1 && (
            <div className="max-w-4xl mx-auto mb-8">
              <div className="bg-white dark:bg-gray-800 rounded-xl p-6 shadow-lg">
                <h2 className="text-xl font-semibold text-gray-900 dark:text-white mb-4">
                  Select Credential to Verify
                </h2>
                <div className="space-y-2">
                  {session.credentials.map((credential) => (
                    <label
                      key={credential.id}
                      className="flex items-center p-3 border border-gray-200 dark:border-gray-700 rounded-lg cursor-pointer hover:bg-gray-50 dark:hover:bg-gray-700"
                    >
                      <input
                        type="radio"
                        name="credential"
                        value={credential.id}
                        checked={selectedCredential?.id === credential.id}
                        onChange={() => setSelectedCredential(credential)}
                        className="mr-3"
                      />
                      <div>
                        <div className="font-medium text-gray-900 dark:text-white">
                          Credential {credential.id.slice(0, 8)}...
                        </div>
                        <div className="text-sm text-gray-500 dark:text-gray-400">
                          Issued: {credential.issuedAt.toLocaleDateString()}
                          • Confidence: {(credential.metadata.confidence * 100).toFixed(1)}%
                        </div>
                      </div>
                    </label>
                  ))}
                </div>
              </div>
            </div>
          )}

          {/* Verification Steps */}
          <div className="max-w-4xl mx-auto">
            <div className="grid lg:grid-cols-2 gap-8">
              {/* Challenge */}
              <div>
                <ChallengeDisplay
                  challenge={verificationChallenge}
                  isLoading={isGeneratingChallenge}
                  onRefresh={generateVerificationChallenge}
                />
              </div>

              {/* Voice Recorder */}
              <div>
                <VoiceRecorder
                  onCredentialCreate={handleVoiceVerification}
                  disabled={!verificationChallenge || !selectedCredential || isVerifying}
                  minDuration={5}
                  maxDuration={30}
                  mode="verify"
                />
                
                {/* Verification Status */}
                {isVerifying && (
                  <div className="mt-4 p-4 bg-blue-50 dark:bg-blue-900/20 rounded-lg">
                    <div className="flex items-center space-x-2">
                      <div className="animate-spin w-5 h-5 border-2 border-blue-500 border-t-transparent rounded-full" />
                      <span className="text-blue-700 dark:text-blue-300">
                        Verifying voice with neural networks...
                      </span>
                    </div>
                  </div>
                )}

                {/* Inline Verification Results */}
                {verificationResult && !isVerifying && (
                  <div className="mt-4">
                    <div className={`p-4 rounded-lg border-2 ${verificationResult.verified 
                      ? 'bg-green-50 dark:bg-green-900/20 border-green-200 dark:border-green-800' 
                      : 'bg-red-50 dark:bg-red-900/20 border-red-200 dark:border-red-800'
                    }`}>
                      <div className="flex items-center space-x-3 mb-4">
                        <div className={`p-2 rounded-full ${verificationResult.verified 
                          ? 'bg-green-500' : 'bg-red-500'
                        }`}>
                          <CheckCircle className="w-6 h-6 text-white" />
                        </div>
                        <div>
                          <h3 className={`text-lg font-semibold ${verificationResult.verified 
                            ? 'text-green-700 dark:text-green-300' 
                            : 'text-red-700 dark:text-red-300'
                          }`}>
                            {verificationResult.verified ? 'Verification Successful!' : 'Verification Failed'}
                          </h3>
                          <p className={`text-sm ${verificationResult.verified 
                            ? 'text-green-600 dark:text-green-400' 
                            : 'text-red-600 dark:text-red-400'
                          }`}>
                            {verificationResult.verified 
                              ? 'Your voice matches the registered credential.'
                              : 'Voice does not match the credential. Try again or use a different credential.'
                            }
                          </p>
                        </div>
                      </div>

                      {/* Verification Metrics */}
                      <div className="grid grid-cols-2 gap-4 text-sm">
                        <div className="space-y-2">
                          <div className="flex justify-between">
                            <span className="text-gray-600 dark:text-gray-300">Confidence:</span>
                            <span className="font-medium text-gray-900 dark:text-white">
                              {(verificationResult.confidence * 100).toFixed(1)}%
                            </span>
                          </div>
                          <div className="flex justify-between">
                            <span className="text-gray-600 dark:text-gray-300">Similarity:</span>
                            <span className="font-medium text-gray-900 dark:text-white">
                              {((verificationResult.metadata?.similarityScore || 0) * 100).toFixed(1)}%
                            </span>
                          </div>
                        </div>
                        <div className="space-y-2">
                          <div className="flex justify-between">
                            <span className="text-gray-600 dark:text-gray-300">Processing:</span>
                            <span className="font-medium text-gray-900 dark:text-white">
                              {verificationResult.details?.processingTime || 'N/A'}
                            </span>
                          </div>
                          <div className="flex justify-between">
                            <span className="text-gray-600 dark:text-gray-300">Audio Quality:</span>
                            <span className="font-medium text-gray-900 dark:text-white">
                              {verificationResult.metadata?.audioQuality || 'N/A'}
                            </span>
                          </div>
                        </div>
                      </div>

                      {/* Quick Actions */}
                      <div className="mt-4 flex space-x-3">
                        <button
                          onClick={() => {
                            setVerificationResult(null);
                            generateVerificationChallenge();
                          }}
                          className="flex-1 py-2 px-4 bg-blue-500 hover:bg-blue-600 text-white rounded-lg font-medium transition-colors text-sm"
                        >
                          Try New Challenge
                        </button>
                        {!verificationResult.verified && (
                          <button
                            onClick={() => {
                              setVerificationResult(null);
                              setVerificationChallenge(null);
                              setCurrentState('register');
                              generateRegistrationChallenge();
                            }}
                            className="flex-1 py-2 px-4 bg-voice-500 hover:bg-voice-600 text-white rounded-lg font-medium transition-colors text-sm"
                          >
                            Register New Voice
                          </button>
                        )}
                      </div>
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>
        </div>
      </div>
    );
  }


  // Other states fallback
  return (
    <div className="min-h-screen bg-gray-100 dark:bg-gray-900 flex items-center justify-center">
      <div className="text-center">
        <div className="animate-spin w-8 h-8 border-2 border-blue-500 border-t-transparent rounded-full mx-auto mb-4" />
        <p className="text-gray-600 dark:text-gray-300">
          State: {currentState} - Implementation in progress...
        </p>
        <button
          onClick={() => setCurrentState('landing')}
          className="mt-4 px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600"
        >
          Back to Home
        </button>
      </div>
    </div>
  );
}