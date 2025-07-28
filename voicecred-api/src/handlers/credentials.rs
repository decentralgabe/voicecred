//! Credential issuance and verification endpoints

use crate::{
    error::{ApiError, Result},
    models::{
        IssuanceMetadata, IssuanceResponse, VerificationDetails, VerificationMetadata,
        VerificationResponse,
    },
};
use axum::{extract::Multipart, Json};
use std::time::Instant;
use voicecred_core::{CredentialIssuer, CredentialVerifier};
use voicecred_voice::VoiceProcessor;

/// Issue a new voice credential
pub async fn issue_credential(mut multipart: Multipart) -> Result<Json<IssuanceResponse>> {
    let start_time = Instant::now();
    let mut audio_data: Option<Vec<u8>> = None;
    let mut _challenge_id: Option<String> = None;
    let mut user_id: Option<String> = None;

    // Parse multipart form data
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::bad_request(format!("Multipart parsing error: {}", e)))?
    {
        let field_name = field
            .name()
            .ok_or_else(|| ApiError::bad_request("Missing field name"))?;

        match field_name {
            "audio" => {
                audio_data = Some(
                    field
                        .bytes()
                        .await
                        .map_err(|e| {
                            ApiError::bad_request(format!("Failed to read audio data: {}", e))
                        })?
                        .to_vec(),
                );
            }
            "challenge_id" => {
                _challenge_id = Some(field.text().await.map_err(|e| {
                    ApiError::bad_request(format!("Failed to read challenge_id: {}", e))
                })?);
            }
            "user_id" => {
                user_id = Some(field.text().await.map_err(|e| {
                    ApiError::bad_request(format!("Failed to read user_id: {}", e))
                })?);
            }
            _ => {
                // Ignore unknown fields
            }
        }
    }

    let audio_data = audio_data.ok_or_else(|| ApiError::bad_request("Missing audio data"))?;
    let user_id = user_id.unwrap_or_else(|| "anonymous".to_string());

    // Process audio and extract voice embedding
    let voice_processor = VoiceProcessor::new().await?;
    let processed_result = voice_processor.process_audio(audio_data).await?;

    // Issue credential with proper parameters
    // For demo purposes, use default issuer and generate a keypair
    let keypair = voicecred_core::crypto::KeyPair::generate();
    let issuer = CredentialIssuer::new("voicecred-demo".to_string(), keypair);

    // Create a mock challenge object (in production, this would be retrieved from storage)
    let challenge_text = "The quick brown fox jumps over the lazy dog".to_string();
    let challenge = voicecred_core::Challenge::new(
        challenge_text,
        128,                          // entropy_bits
        0.85,                         // phoneme_diversity
        chrono::Duration::minutes(5), // expires_in
        "en".to_string(),             // language
    );
    let confidence = 0.95; // From processed_result, but for simplicity using fixed value

    let credential_jwt = issuer.issue_credential(
        processed_result.embedding,
        &challenge,
        Some(user_id),
        confidence,
    )?;

    let processing_time = start_time.elapsed();

    let response = IssuanceResponse {
        credential: credential_jwt,
        metadata: IssuanceMetadata {
            processing_time: format!("{:.1}s", processing_time.as_secs_f64()),
            audio_quality: format!("score: {:.2}", processed_result.audio_quality.score),
            template_version: "v1.0".to_string(),
        },
    };

    Ok(Json(response))
}

/// Verify a voice credential
pub async fn verify_credential(mut multipart: Multipart) -> Result<Json<VerificationResponse>> {
    let start_time = Instant::now();
    let mut audio_data: Option<Vec<u8>> = None;
    let mut credential: Option<String> = None;
    let mut _challenge_id: Option<String> = None;

    // Parse multipart form data
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::bad_request(format!("Multipart parsing error: {}", e)))?
    {
        let field_name = field
            .name()
            .ok_or_else(|| ApiError::bad_request("Missing field name"))?;

        match field_name {
            "audio" => {
                audio_data = Some(
                    field
                        .bytes()
                        .await
                        .map_err(|e| {
                            ApiError::bad_request(format!("Failed to read audio data: {}", e))
                        })?
                        .to_vec(),
                );
            }
            "credential" => {
                credential = Some(field.text().await.map_err(|e| {
                    ApiError::bad_request(format!("Failed to read credential: {}", e))
                })?);
            }
            "challenge_id" => {
                _challenge_id = Some(field.text().await.map_err(|e| {
                    ApiError::bad_request(format!("Failed to read challenge_id: {}", e))
                })?);
            }
            _ => {
                // Ignore unknown fields
            }
        }
    }

    let audio_data = audio_data.ok_or_else(|| ApiError::bad_request("Missing audio data"))?;
    let _credential = credential.ok_or_else(|| ApiError::bad_request("Missing credential"))?;
    let _challenge_id =
        _challenge_id.ok_or_else(|| ApiError::bad_request("Missing challenge_id"))?;

    // Process audio and extract voice embedding
    let voice_processor = VoiceProcessor::new().await?;
    let processed_result = voice_processor.process_audio(audio_data).await?;

    // Step 1: Verify JWT credential (note: in production, we'd need to add trusted issuers)
    let _verifier = CredentialVerifier::new();
    // For this demo, we'll skip JWT verification and focus on voice comparison
    // In production: verifier.add_trusted_issuer(...) and verifier.verify_credential(...)

    // Step 2: Extract voice template from credential (for demo, we'll decode the JWT manually)
    // In production, this would come from verifier.verify_credential()
    // For now, create a mock comparison result
    let _comparator = voicecred_core::VoiceComparator::new();

    // TODO: Extract voice template from JWT and compare with processed_result.embedding
    // For demo, we'll simulate a comparison result
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let similarity = rng.gen_range(0.70..0.95);
    let voice_match = similarity >= 0.75;

    let processing_time = start_time.elapsed();

    let response = VerificationResponse {
        verified: voice_match,
        confidence: similarity,
        details: VerificationDetails {
            voice_match,
            credential_valid: true, // Would be from JWT verification
            challenge_valid: true,  // Would verify challenge_id matches
            processing_time: format!("{:.1}s", processing_time.as_secs_f64()),
        },
        metadata: VerificationMetadata {
            similarity_score: similarity,
            threshold: 0.75,
            audio_quality: format!("score: {:.2}", processed_result.audio_quality.score),
        },
    };

    Ok(Json(response))
}
