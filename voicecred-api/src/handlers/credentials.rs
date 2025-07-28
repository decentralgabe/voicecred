//! Credential issuance and verification endpoints

use crate::{
    error::{ApiError, Result},
    models::{IssuanceMetadata, IssuanceResponse, VerificationDetails, VerificationMetadata, VerificationResponse},
};
use axum::{extract::Multipart, Json};
use serde_json::json;

/// Issue a new voice credential
pub async fn issue_credential(mut multipart: Multipart) -> Result<Json<IssuanceResponse>> {
    let mut audio_data: Option<Vec<u8>> = None;
    let mut challenge_id: Option<String> = None;
    let mut user_id: Option<String> = None;

    // Parse multipart form data
    while let Some(field) = multipart.next_field().await
        .map_err(|e| ApiError::bad_request(format!("Multipart parsing error: {}", e)))? {
        let field_name = field.name().ok_or_else(|| ApiError::bad_request("Missing field name"))?;
        
        match field_name {
            "audio" => {
                audio_data = Some(field.bytes().await
                    .map_err(|e| ApiError::bad_request(format!("Failed to read audio data: {}", e)))?.to_vec());
            }
            "challenge_id" => {
                challenge_id = Some(field.text().await
                    .map_err(|e| ApiError::bad_request(format!("Failed to read challenge_id: {}", e)))?);
            }
            "user_id" => {
                user_id = Some(field.text().await
                    .map_err(|e| ApiError::bad_request(format!("Failed to read user_id: {}", e)))?);
            }
            _ => {
                // Ignore unknown fields
            }
        }
    }

    let _audio_data = audio_data.ok_or_else(|| ApiError::bad_request("Missing audio data"))?;
    let _challenge_id = challenge_id.ok_or_else(|| ApiError::bad_request("Missing challenge_id"))?;

    // TODO: Implement actual credential issuance with voice processing
    // This is a placeholder JWT response
    let credential_jwt = "eyJhbGciOiJFZERTQSIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJ0ZXN0LWlzc3VlciIsInN1YiI6InVzZXItaWQiLCJhdWQiOiJ2b2ljZWNyZWQiLCJleHAiOjIwNzA5MDQwMDAsIm5iZiI6MTY0MDk5NTIwMCwiaWF0IjoxNjQwOTk1MjAwLCJqdGkiOiJwbGFjZWhvbGRlci1qd3QtaWQiLCJ2b2ljZV90ZW1wbGF0ZSI6InBsYWNlaG9sZGVyLXRlbXBsYXRlIiwiY2hhbGxlbmdlX2lkIjoicGxhY2Vob2xkZXItY2hhbGxlbmdlIiwiY29uZmlkZW5jZSI6MC45NSwidGVtcGxhdGVfdmVyc2lvbiI6InYxLjAiLCJjcmVkZW50aWFsX3R5cGUiOiJWb2ljZUNyZWRlbnRpYWwifQ.placeholder-signature".to_string();
    
    let response = IssuanceResponse {
        credential: credential_jwt,
        metadata: IssuanceMetadata {
            processing_time: "1.2s".to_string(),
            audio_quality: "high".to_string(),
            template_version: "v1.0".to_string(),
        },
    };

    Ok(Json(response))
}

/// Verify a voice credential
pub async fn verify_credential(mut multipart: Multipart) -> Result<Json<VerificationResponse>> {
    let mut audio_data: Option<Vec<u8>> = None;
    let mut credential: Option<String> = None;
    let mut challenge_id: Option<String> = None;

    // Parse multipart form data
    while let Some(field) = multipart.next_field().await
        .map_err(|e| ApiError::bad_request(format!("Multipart parsing error: {}", e)))? {
        let field_name = field.name().ok_or_else(|| ApiError::bad_request("Missing field name"))?;
        
        match field_name {
            "audio" => {
                audio_data = Some(field.bytes().await
                    .map_err(|e| ApiError::bad_request(format!("Failed to read audio data: {}", e)))?.to_vec());
            }
            "credential" => {
                credential = Some(field.text().await
                    .map_err(|e| ApiError::bad_request(format!("Failed to read credential: {}", e)))?);
            }
            "challenge_id" => {
                challenge_id = Some(field.text().await
                    .map_err(|e| ApiError::bad_request(format!("Failed to read challenge_id: {}", e)))?);
            }
            _ => {
                // Ignore unknown fields
            }
        }
    }

    let _audio_data = audio_data.ok_or_else(|| ApiError::bad_request("Missing audio data"))?;
    let _credential = credential.ok_or_else(|| ApiError::bad_request("Missing credential"))?;
    let _challenge_id = challenge_id.ok_or_else(|| ApiError::bad_request("Missing challenge_id"))?;

    // TODO: Implement actual credential verification
    // This is a placeholder response
    let response = VerificationResponse {
        verified: true,
        confidence: 0.87,
        details: VerificationDetails {
            voice_match: true,
            credential_valid: true,
            challenge_valid: true,
            processing_time: "0.8s".to_string(),
        },
        metadata: VerificationMetadata {
            similarity_score: 0.87,
            threshold: 0.75,
            audio_quality: "medium".to_string(),
        },
    };

    Ok(Json(response))
}