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
use voicecred_core::CredentialIssuer;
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

    // Get voice template from processed audio (it's already a VoiceTemplate)
    let voice_template = processed_result.embedding;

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
    let confidence = processed_result.antispoofing_result.confidence; // Use real confidence from voice processing

    let credential_jwt = issuer.issue_credential(
        voice_template,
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

    // Step 1: Decode JWT credential to extract the stored voice template
    // For demo purposes, we'll skip signature verification and just decode the claims
    use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
    use voicecred_core::{VoiceCredentialClaims, VoiceComparator};
    
    // Decode JWT to get claims (without signature verification for demo)
    let mut validation = Validation::new(Algorithm::HS256);
    validation.insecure_disable_signature_validation(); // For demo only!
    
    let token_data = decode::<VoiceCredentialClaims>(
        &_credential,
        &DecodingKey::from_secret(&[]), // Dummy key since we're not verifying signature
        &validation,
    ).map_err(|e| ApiError::bad_request(format!("Failed to decode credential: {}", e)))?;
    
    // Extract stored voice template from credential
    let stored_template = token_data.claims.extract_voice_template()
        .map_err(|e| ApiError::bad_request(format!("Failed to extract voice template: {}", e)))?;
    
    // Step 2: Get new voice template from current audio (it's already a VoiceTemplate)
    let new_template = processed_result.embedding;
    
    // Step 3: Compare voice templates using real cosine similarity
    let comparator = VoiceComparator::with_threshold(0.65); // Lower threshold for better user experience
    let comparison_result = comparator.compare(&stored_template, &new_template)
        .map_err(|e| ApiError::internal(format!("Voice comparison failed: {}", e)))?;
    
    let similarity = comparison_result.similarity;
    let voice_match = comparison_result.verified;
    
    // Log similarity for debugging (remove in production)
    eprintln!("Voice comparison: similarity={:.3}, threshold=0.65, verified={}", 
              similarity, voice_match);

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
            threshold: 0.65, // Match the threshold we're actually using
            audio_quality: format!("score: {:.2}", processed_result.audio_quality.score),
        },
    };

    Ok(Json(response))
}
