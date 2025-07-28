// Voice credential display and management component

import { useState } from 'react';
import { Eye, EyeOff, Copy, Check, Shield, Clock, Mic } from 'lucide-react';
import type { VoiceCredential } from '../types/app';

interface CredentialCardProps {
  credential: VoiceCredential;
  onSelect?: (credential: VoiceCredential) => void;
  isSelected?: boolean;
  showDetails?: boolean;
  className?: string;
}

export default function CredentialCard({
  credential,
  onSelect,
  isSelected = false,
  showDetails = false,
  className = '',
}: CredentialCardProps) {
  const [showToken, setShowToken] = useState(false);
  const [copied, setCopied] = useState(false);
  const [showClaims, setShowClaims] = useState(false);

  const handleCopy = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (error) {
      console.error('Failed to copy text:', error);
    }
  };

  const formatJWT = (jwt: string) => {
    if (!showToken) {
      return `${jwt.substring(0, 20)}...${jwt.substring(jwt.length - 20)}`;
    }
    return jwt;
  };

  const getConfidenceColor = (confidence: number) => {
    if (confidence >= 0.9) return 'text-green-600 dark:text-green-400';
    if (confidence >= 0.7) return 'text-yellow-600 dark:text-yellow-400';
    return 'text-red-600 dark:text-red-400';
  };

  const getConfidenceLabel = (confidence: number) => {
    if (confidence >= 0.95) return 'Excellent';
    if (confidence >= 0.85) return 'Very Good';
    if (confidence >= 0.75) return 'Good';
    if (confidence >= 0.65) return 'Fair';
    return 'Poor';
  };

  const isExpired = credential.claims?.exp && Date.now() > credential.claims.exp * 1000;

  return (
    <div
      className={`
        bg-white dark:bg-gray-800 rounded-xl shadow-lg border-2 transition-all duration-200
        ${isSelected 
          ? 'border-blue-500 dark:border-blue-400 shadow-blue-200 dark:shadow-blue-900/20' 
          : 'border-gray-200 dark:border-gray-700 hover:border-gray-300 dark:hover:border-gray-600'
        }
        ${onSelect ? 'cursor-pointer' : ''}
        ${className}
      `}
      onClick={() => onSelect?.(credential)}
    >
      {/* Header */}
      <div className="p-4 border-b border-gray-200 dark:border-gray-700">
        <div className="flex items-center justify-between">
          <div className="flex items-center space-x-3">
            <div className={`
              p-2 rounded-lg
              ${isExpired 
                ? 'bg-red-100 dark:bg-red-900/20 text-red-600 dark:text-red-400'
                : 'bg-voice-100 dark:bg-voice-900/20 text-voice-600 dark:text-voice-400'
              }
            `}>
              <Shield className="w-5 h-5" />
            </div>
            <div>
              <h3 className="font-semibold text-gray-900 dark:text-white">
                Voice Credential
              </h3>
              <p className="text-sm text-gray-500 dark:text-gray-400">
                ID: {credential.id.substring(0, 8)}...
              </p>
            </div>
          </div>
          
          <div className="flex items-center space-x-2">
            {isExpired && (
              <span className="px-2 py-1 text-xs font-medium bg-red-100 dark:bg-red-900/30 text-red-800 dark:text-red-300 rounded-full">
                Expired
              </span>
            )}
            <span className={`
              px-2 py-1 text-xs font-medium rounded-full
              ${getConfidenceColor(credential.metadata.confidence)} 
              bg-gray-100 dark:bg-gray-700
            `}>
              {getConfidenceLabel(credential.metadata.confidence)}
            </span>
          </div>
        </div>
      </div>

      {/* Metadata */}
      <div className="p-4">
        <div className="grid grid-cols-2 gap-4 mb-4">
          <div className="flex items-center space-x-2">
            <Mic className="w-4 h-4 text-gray-400" />
            <div>
              <div className="text-sm text-gray-600 dark:text-gray-400">Confidence</div>
              <div className={`font-medium ${getConfidenceColor(credential.metadata.confidence)}`}>
                {(credential.metadata.confidence * 100).toFixed(1)}%
              </div>
            </div>
          </div>
          
          <div className="flex items-center space-x-2">
            <Clock className="w-4 h-4 text-gray-400" />
            <div>
              <div className="text-sm text-gray-600 dark:text-gray-400">Processing</div>
              <div className="font-medium text-gray-900 dark:text-white">
                {credential.metadata.processingTime}
              </div>
            </div>
          </div>
          
          <div className="flex items-center space-x-2">
            <Shield className="w-4 h-4 text-gray-400" />
            <div>
              <div className="text-sm text-gray-600 dark:text-gray-400">Quality</div>
              <div className="font-medium text-gray-900 dark:text-white">
                {credential.metadata.audioQuality}
              </div>
            </div>
          </div>
          
          <div className="flex items-center space-x-2">
            <Clock className="w-4 h-4 text-gray-400" />
            <div>
              <div className="text-sm text-gray-600 dark:text-gray-400">Issued</div>
              <div className="font-medium text-gray-900 dark:text-white">
                {credential.issuedAt.toLocaleTimeString()}
              </div>
            </div>
          </div>
        </div>

        {/* Challenge Information */}
        <div className="mb-4 p-3 bg-gray-50 dark:bg-gray-700 rounded-lg">
          <div className="text-sm text-gray-600 dark:text-gray-400 mb-1">
            Challenge Text:
          </div>
          <p className="text-sm text-gray-900 dark:text-white italic">
            "{credential.challenge.text.length > 100 
              ? credential.challenge.text.substring(0, 100) + '...'
              : credential.challenge.text}"
          </p>
        </div>

        {/* JWT Token */}
        <div className="mb-4">
          <div className="flex items-center justify-between mb-2">
            <span className="text-sm font-medium text-gray-700 dark:text-gray-300">
              JWT Token
            </span>
            <div className="flex items-center space-x-2">
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  setShowToken(!showToken);
                }}
                className="p-1 text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-200 rounded"
                title={showToken ? 'Hide token' : 'Show token'}
              >
                {showToken ? <EyeOff className="w-4 h-4" /> : <Eye className="w-4 h-4" />}
              </button>
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  handleCopy(credential.jwt);
                }}
                className="p-1 text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-200 rounded"
                title="Copy token"
              >
                {copied ? <Check className="w-4 h-4 text-green-500" /> : <Copy className="w-4 h-4" />}
              </button>
            </div>
          </div>
          <div className="p-3 bg-gray-100 dark:bg-gray-700 rounded-lg font-mono text-xs text-gray-700 dark:text-gray-300 break-all">
            {formatJWT(credential.jwt)}
          </div>
        </div>

        {/* JWT Claims (if available) */}
        {showDetails && credential.claims && (
          <div>
            <button
              onClick={(e) => {
                e.stopPropagation();
                setShowClaims(!showClaims);
              }}
              className="flex items-center space-x-2 text-sm text-blue-600 dark:text-blue-400 hover:text-blue-800 dark:hover:text-blue-300 mb-2"
            >
              <span>{showClaims ? 'Hide' : 'Show'} JWT Claims</span>
            </button>
            
            {showClaims && (
              <div className="p-3 bg-gray-50 dark:bg-gray-700 rounded-lg">
                <div className="space-y-2 text-sm">
                  {credential.claims.iss && (
                    <div className="flex justify-between">
                      <span className="text-gray-600 dark:text-gray-400">Issuer:</span>
                      <span className="text-gray-900 dark:text-white font-mono">
                        {credential.claims.iss}
                      </span>
                    </div>
                  )}
                  {credential.claims.sub && (
                    <div className="flex justify-between">
                      <span className="text-gray-600 dark:text-gray-400">Subject:</span>
                      <span className="text-gray-900 dark:text-white font-mono">
                        {credential.claims.sub}
                      </span>
                    </div>
                  )}
                  <div className="flex justify-between">
                    <span className="text-gray-600 dark:text-gray-400">Template:</span>
                    <span className="text-gray-900 dark:text-white font-mono text-xs">
                      {credential.claims.voice_template.substring(0, 20)}...
                    </span>
                  </div>
                  {credential.claims.exp && (
                    <div className="flex justify-between">
                      <span className="text-gray-600 dark:text-gray-400">Expires:</span>
                      <span className={`font-mono ${isExpired ? 'text-red-600 dark:text-red-400' : 'text-gray-900 dark:text-white'}`}>
                        {new Date(credential.claims.exp * 1000).toLocaleString()}
                      </span>
                    </div>
                  )}
                </div>
              </div>
            )}
          </div>
        )}
      </div>

      {/* Actions */}
      {onSelect && (
        <div className="px-4 pb-4">
          <button
            onClick={(e) => {
              e.stopPropagation();
              onSelect(credential);
            }}
            className={`
              w-full py-2 px-4 rounded-lg font-medium transition-colors
              ${isSelected
                ? 'bg-blue-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
              }
            `}
          >
            {isSelected ? 'Selected' : 'Select for Verification'}
          </button>
        </div>
      )}
    </div>
  );
}