// Challenge text display component

import { useState } from 'react';
import { RefreshCw, Copy, Check } from 'lucide-react';
import type { Challenge } from '../types/app';

interface ChallengeDisplayProps {
  challenge: Challenge | null;
  isLoading?: boolean;
  onRefresh?: () => void;
  className?: string;
}

export default function ChallengeDisplay({
  challenge,
  isLoading = false,
  onRefresh,
  className = '',
}: ChallengeDisplayProps) {
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    if (!challenge?.text) return;
    
    try {
      await navigator.clipboard.writeText(challenge.text);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (error) {
      console.error('Failed to copy text:', error);
    }
  };

  const formatTimeRemaining = (expiresAt: Date) => {
    const now = new Date();
    const timeLeft = expiresAt.getTime() - now.getTime();
    
    if (timeLeft <= 0) return 'Expired';
    
    const minutes = Math.floor(timeLeft / (1000 * 60));
    const seconds = Math.floor((timeLeft % (1000 * 60)) / 1000);
    
    return `${minutes}:${seconds.toString().padStart(2, '0')}`;
  };

  if (isLoading) {
    return (
      <div className={`bg-white dark:bg-gray-800 rounded-xl p-6 shadow-lg ${className}`}>
        <div className="animate-pulse">
          <div className="h-4 bg-gray-200 dark:bg-gray-700 rounded w-1/4 mb-4"></div>
          <div className="space-y-3">
            <div className="h-4 bg-gray-200 dark:bg-gray-700 rounded w-full"></div>
            <div className="h-4 bg-gray-200 dark:bg-gray-700 rounded w-3/4"></div>
            <div className="h-4 bg-gray-200 dark:bg-gray-700 rounded w-1/2"></div>
          </div>
        </div>
      </div>
    );
  }

  if (!challenge) {
    return (
      <div className={`bg-white dark:bg-gray-800 rounded-xl p-6 shadow-lg ${className}`}>
        <div className="text-center text-gray-500 dark:text-gray-400">
          <div className="text-lg mb-2">No challenge available</div>
          {onRefresh && (
            <button
              onClick={onRefresh}
              className="text-blue-500 hover:text-blue-600 dark:text-blue-400 dark:hover:text-blue-300 text-sm underline"
            >
              Generate new challenge
            </button>
          )}
        </div>
      </div>
    );
  }

  const timeRemaining = formatTimeRemaining(challenge.expiresAt);
  const isExpired = challenge.expiresAt.getTime() <= Date.now();

  return (
    <div className={`bg-white dark:bg-gray-800 rounded-xl p-6 shadow-lg ${className}`}>
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <div className="flex items-center space-x-2">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-white">
            Voice Challenge
          </h3>
          <span className="px-2 py-1 text-xs font-medium bg-blue-100 dark:bg-blue-900/30 text-blue-800 dark:text-blue-300 rounded-full">
            ID: {challenge.id.substring(0, 8)}...
          </span>
        </div>
        
        <div className="flex items-center space-x-2">
          <button
            onClick={handleCopy}
            className="p-2 text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-200 rounded-lg hover:bg-gray-100 dark:hover:bg-gray-700 transition-colors"
            title="Copy challenge text"
          >
            {copied ? <Check className="w-4 h-4 text-green-500" /> : <Copy className="w-4 h-4" />}
          </button>
          
          {onRefresh && (
            <button
              onClick={onRefresh}
              className="p-2 text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-200 rounded-lg hover:bg-gray-100 dark:hover:bg-gray-700 transition-colors"
              title="Generate new challenge"
            >
              <RefreshCw className="w-4 h-4" />
            </button>
          )}
        </div>
      </div>

      {/* Challenge Text */}
      <div className="mb-4">
        <div className="text-sm text-gray-600 dark:text-gray-400 mb-2">
          Please read the following text clearly:
        </div>
        <div className="p-4 bg-gray-50 dark:bg-gray-700 rounded-lg border-l-4 border-blue-500">
          <p className="text-lg leading-relaxed text-gray-900 dark:text-white font-medium">
            "{challenge.text}"
          </p>
        </div>
      </div>

      {/* Challenge Metadata */}
      <div className="flex items-center justify-between text-sm">
        <div className="flex items-center space-x-4">
          <span className="text-gray-600 dark:text-gray-400">
            Created: {challenge.createdAt.toLocaleTimeString()}
          </span>
          {challenge.entropy && (
            <span className="text-gray-600 dark:text-gray-400">
              Entropy: {challenge.entropy} bits
            </span>
          )}
        </div>
        
        <div className={`font-medium ${
          isExpired 
            ? 'text-red-600 dark:text-red-400' 
            : 'text-green-600 dark:text-green-400'
        }`}>
          {isExpired ? 'Expired' : `Expires in ${timeRemaining}`}
        </div>
      </div>

      {/* Expiration Warning */}
      {isExpired && (
        <div className="mt-3 p-3 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg">
          <p className="text-sm text-red-700 dark:text-red-400">
            This challenge has expired. Please generate a new one to continue.
          </p>
        </div>
      )}

      {/* Reading Tips */}
      <div className="mt-4 p-3 bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-lg">
        <div className="text-sm text-blue-800 dark:text-blue-300">
          <div className="font-medium mb-1">📝 Recording Tips:</div>
          <ul className="text-xs space-y-1 ml-4">
            <li>• Speak clearly and at a normal pace</li>
            <li>• Read the entire text as shown</li>
            <li>• Ensure good audio quality (no background noise)</li>
            <li>• Minimum 3 seconds, maximum 30 seconds</li>
          </ul>
        </div>
      </div>
    </div>
  );
}