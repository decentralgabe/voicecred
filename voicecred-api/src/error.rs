//! Error handling for VoiceCred API

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

/// Result type alias for API operations
pub type Result<T> = std::result::Result<T, ApiError>;

/// API error types
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Audio processing error: {0}")]
    AudioProcessing(String),

    #[error("Voice processing error: {0}")]
    VoiceProcessing(#[from] voicecred_voice::VoiceProcessingError),

    #[error("Core error: {0}")]
    Core(#[from] voicecred_core::VoiceCredError),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Multipart error: {0}")]
    Multipart(#[from] multer::Error),

    #[error("Internal server error: {0}")]
    Internal(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Not found")]
    NotFound,
}

impl ApiError {
    /// Create a validation error
    pub fn validation<S: Into<String>>(msg: S) -> Self {
        Self::Validation(msg.into())
    }

    /// Create an audio processing error
    pub fn audio_processing<S: Into<String>>(msg: S) -> Self {
        Self::AudioProcessing(msg.into())
    }

    /// Create an internal error
    pub fn internal<S: Into<String>>(msg: S) -> Self {
        Self::Internal(msg.into())
    }

    /// Create a bad request error
    pub fn bad_request<S: Into<String>>(msg: S) -> Self {
        Self::BadRequest(msg.into())
    }

    /// Get the HTTP status code for this error
    pub fn status_code(&self) -> StatusCode {
        match self {
            ApiError::Validation(_) | ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::AudioProcessing(_) => StatusCode::UNPROCESSABLE_ENTITY,
            ApiError::VoiceProcessing(_) => StatusCode::UNPROCESSABLE_ENTITY,
            ApiError::Serialization(_) => StatusCode::BAD_REQUEST,
            ApiError::Multipart(_) => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let body = Json(json!({
            "error": {
                "message": self.to_string(),
                "type": match self {
                    ApiError::Validation(_) => "validation_error",
                    ApiError::AudioProcessing(_) => "audio_processing_error",
                    ApiError::VoiceProcessing(_) => "voice_processing_error",
                    ApiError::Core(_) => "core_error",
                    ApiError::Database(_) => "database_error",
                    ApiError::Serialization(_) => "serialization_error",
                    ApiError::Io(_) => "io_error",
                    ApiError::Multipart(_) => "multipart_error",
                    ApiError::Internal(_) => "internal_error",
                    ApiError::BadRequest(_) => "bad_request",
                    ApiError::Unauthorized => "unauthorized",
                    ApiError::NotFound => "not_found",
                }
            }
        }));

        (status, body).into_response()
    }
}
