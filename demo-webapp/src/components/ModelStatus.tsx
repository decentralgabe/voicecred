// SpeechBrain model status indicator component

import { useEffect, useState } from 'react';
import { Activity, AlertCircle, CheckCircle, RefreshCw, Cpu, Zap } from 'lucide-react';
import { apiService } from '../services/api';
import type { ModelStatus } from '../types/app';

interface ModelStatusProps {
  onStatusChange?: (status: ModelStatus) => void;
  autoRefresh?: boolean;
  refreshInterval?: number;
  className?: string;
}

export default function ModelStatus({
  onStatusChange,
  autoRefresh = true,
  refreshInterval = 30000, // 30 seconds
  className = '',
}: ModelStatusProps) {
  const [status, setStatus] = useState<ModelStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchStatus = async () => {
    try {
      setLoading(true);
      setError(null);
      
      const health = await apiService.checkHealth();
      
      const modelStatus: ModelStatus = {
        isLoaded: health.speechbrain_status?.model_loaded ?? false,
        modelVersion: health.speechbrain_status?.model_version ?? 'Unknown',
        embeddingDimensions: health.speechbrain_status?.embedding_dimensions ?? 0,
        isHealthy: health.status === 'healthy',
        lastChecked: new Date(),
      };
      
      setStatus(modelStatus);
      onStatusChange?.(modelStatus);
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'Failed to check model status';
      setError(errorMessage);
      
      // Create error status
      const errorStatus: ModelStatus = {
        isLoaded: false,
        modelVersion: 'Error',
        embeddingDimensions: 0,
        isHealthy: false,
        lastChecked: new Date(),
      };
      
      setStatus(errorStatus);
      onStatusChange?.(errorStatus);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchStatus();
    
    if (autoRefresh) {
      const interval = setInterval(fetchStatus, refreshInterval);
      return () => clearInterval(interval);
    }
  }, [autoRefresh, refreshInterval]);

  const getStatusIcon = () => {
    if (loading) return <RefreshCw className="w-5 h-5 animate-spin" />;
    if (error || !status?.isHealthy) return <AlertCircle className="w-5 h-5 text-red-500" />;
    if (status?.isLoaded) return <CheckCircle className="w-5 h-5 text-green-500" />;
    return <Activity className="w-5 h-5 text-yellow-500" />;
  };

  const getStatusColor = () => {
    if (loading) return 'border-gray-300 dark:border-gray-600';
    if (error || !status?.isHealthy) return 'border-red-300 dark:border-red-600';
    if (status?.isLoaded) return 'border-green-300 dark:border-green-600';
    return 'border-yellow-300 dark:border-yellow-600';
  };

  const getStatusText = () => {
    if (loading) return 'Checking...';
    if (error) return 'Connection Error';
    if (!status?.isHealthy) return 'Service Unavailable';
    if (status?.isLoaded) return 'Neural Network Ready';
    return 'Model Loading...';
  };

  return (
    <div className={`bg-white dark:bg-gray-800 rounded-xl p-4 border-2 ${getStatusColor()} ${className}`}>
      {/* Header */}
      <div className="flex items-center justify-between mb-3">
        <div className="flex items-center space-x-2">
          {getStatusIcon()}
          <h3 className="font-semibold text-gray-900 dark:text-white">
            SpeechBrain Status
          </h3>
        </div>
        
        <button
          onClick={fetchStatus}
          disabled={loading}
          className="p-1 text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-200 rounded transition-colors disabled:cursor-not-allowed"
          title="Refresh status"
        >
          <RefreshCw className={`w-4 h-4 ${loading ? 'animate-spin' : ''}`} />
        </button>
      </div>

      {/* Status Information */}
      <div className="space-y-3">
        {/* Main Status */}
        <div className="flex items-center justify-between">
          <span className="text-sm text-gray-600 dark:text-gray-400">Status:</span>
          <span className={`
            text-sm font-medium
            ${error || !status?.isHealthy 
              ? 'text-red-600 dark:text-red-400' 
              : status?.isLoaded 
                ? 'text-green-600 dark:text-green-400'
                : 'text-yellow-600 dark:text-yellow-400'
            }
          `}>
            {getStatusText()}
          </span>
        </div>

        {/* Model Details */}
        {status && !error && (
          <>
            <div className="flex items-center justify-between">
              <span className="text-sm text-gray-600 dark:text-gray-400">Model:</span>
              <span className="text-sm text-gray-900 dark:text-white font-mono">
                {status.modelVersion}
              </span>
            </div>

            {status.embeddingDimensions > 0 && (
              <div className="flex items-center justify-between">
                <span className="text-sm text-gray-600 dark:text-gray-400">Dimensions:</span>
                <span className="text-sm text-gray-900 dark:text-white font-mono">
                  {status.embeddingDimensions}D
                </span>
              </div>
            )}

            <div className="flex items-center justify-between">
              <span className="text-sm text-gray-600 dark:text-gray-400">Last Check:</span>
              <span className="text-sm text-gray-900 dark:text-white">
                {status.lastChecked.toLocaleTimeString()}
              </span>
            </div>
          </>
        )}

        {/* Error Display */}
        {error && (
          <div className="p-2 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded">
            <p className="text-sm text-red-700 dark:text-red-400">{error}</p>
          </div>
        )}

        {/* Model Features */}
        {status?.isLoaded && !error && (
          <div className="pt-2 border-t border-gray-200 dark:border-gray-700">
            <div className="flex items-center justify-center space-x-4 text-xs text-gray-500 dark:text-gray-400">
              <div className="flex items-center space-x-1">
                <Cpu className="w-3 h-3" />
                <span>ECAPA-TDNN</span>
              </div>
              <div className="flex items-center space-x-1">
                <Zap className="w-3 h-3" />
                <span>Real-time</span>
              </div>
              <div className="flex items-center space-x-1">
                <Activity className="w-3 h-3" />
                <span>PyO3</span>
              </div>
            </div>
          </div>
        )}
      </div>

      {/* Performance Indicator */}
      {status?.isLoaded && !error && (
        <div className="mt-3 pt-2 border-t border-gray-200 dark:border-gray-700">
          <div className="flex items-center justify-between text-xs">
            <span className="text-gray-500 dark:text-gray-400">Neural Network:</span>
            <div className="flex items-center space-x-1">
              <div className="w-2 h-2 bg-green-500 rounded-full animate-pulse"></div>
              <span className="text-green-600 dark:text-green-400 font-medium">Active</span>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}