//! Request and response models for the API

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Challenge generation request
#[derive(Debug, Deserialize)]
pub struct GenerateChallengeRequest {
    /// Optional custom expiration in seconds
    pub expires_in: Option<u64>,
}

/// Challenge generation response
#[derive(Debug, Serialize)]
pub struct ChallengeResponse {
    pub challenge: ChallengeData,
}

/// Challenge data
#[derive(Debug, Serialize)]
pub struct ChallengeData {
    pub id: Uuid,
    pub text: String,
    #[serde(rename = "expiresAt")]
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub entropy: u32,
    pub language: String,
}

/// Credential issuance response
#[derive(Debug, Serialize)]
pub struct IssuanceResponse {
    pub credential: String, // JWT token
    pub metadata: IssuanceMetadata,
}

/// Issuance metadata
#[derive(Debug, Serialize)]
pub struct IssuanceMetadata {
    #[serde(rename = "processingTime")]
    pub processing_time: String,
    #[serde(rename = "audioQuality")]
    pub audio_quality: String,
    #[serde(rename = "templateVersion")]  
    pub template_version: String,
}

/// Verification response
#[derive(Debug, Serialize)]
pub struct VerificationResponse {
    pub verified: bool,
    pub confidence: f32,
    pub details: VerificationDetails,
    pub metadata: VerificationMetadata,
}

/// Verification details
#[derive(Debug, Serialize)]
pub struct VerificationDetails {
    #[serde(rename = "voiceMatch")]
    pub voice_match: bool,
    #[serde(rename = "credentialValid")]
    pub credential_valid: bool,
    #[serde(rename = "challengeValid")]
    pub challenge_valid: bool,
    #[serde(rename = "processingTime")]
    pub processing_time: String,
}

/// Verification metadata
#[derive(Debug, Serialize)]
pub struct VerificationMetadata {
    #[serde(rename = "similarityScore")]
    pub similarity_score: f32,
    pub threshold: f32,
    #[serde(rename = "audioQuality")]
    pub audio_quality: String,
}