//! Health check endpoint

use axum::Json;
use serde_json::{json, Value};

/// Health check endpoint with SpeechBrain model status
pub async fn health_check() -> Json<Value> {
    // Check SpeechBrain model status
    let speechbrain_status = check_speechbrain_status().await;
    
    Json(json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now(),
        "version": env!("CARGO_PKG_VERSION"),
        "speechbrain_status": speechbrain_status
    }))
}

/// Check SpeechBrain model availability
async fn check_speechbrain_status() -> Value {
    // Try to create a voice processor to check model status
    match voicecred_voice::VoiceProcessor::new().await {
        Ok(_processor) => {
            json!({
                "model_loaded": true,
                "model_version": "speechbrain/spkrec-ecapa-voxceleb",
                "embedding_dimensions": 192
            })
        },
        Err(error) => {
            json!({
                "model_loaded": false,
                "model_version": "unavailable", 
                "embedding_dimensions": 0,
                "error": error.to_string()
            })
        }
    }
}