//! Challenge generation endpoints

use crate::{
    error::{ApiError, Result},
    models::{ChallengeData, ChallengeResponse, GenerateChallengeRequest},
};
use axum::{extract::Query, Json};
use voicecred_core::ChallengeGenerator;

/// Generate a new voice challenge
pub async fn generate_challenge(
    Query(params): Query<GenerateChallengeRequest>,
) -> Result<Json<ChallengeResponse>> {
    // Create challenge generator
    let generator = ChallengeGenerator::new();
    
    // Generate challenge with custom expiration if provided
    let challenge = if let Some(expires_in) = params.expires_in {
        let expiry = chrono::Duration::seconds(expires_in as i64);
        generator.generate_with_expiry(expiry)?
    } else {
        generator.generate()?
    };

    // Convert to API response format
    let challenge_data = ChallengeData {
        id: challenge.id,
        text: challenge.text,
        expires_at: challenge.expires_at,
        entropy: challenge.entropy_bits,
        language: challenge.language,
    };

    Ok(Json(ChallengeResponse {
        challenge: challenge_data,
    }))
}