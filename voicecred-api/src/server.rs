//! Main server setup and routing

use crate::{
    handlers::{api_info, generate_challenge, health_check, issue_credential, verify_credential},
    middleware::{cors_layer, logging_layer},
};
use axum::{
    routing::{get, post},
    Router,
};

/// Create the main application router
pub fn create_app() -> Router {
    Router::new()
        // Health check endpoint
        .route("/health", get(health_check))
        // API v1 routes
        .route("/api/v1", get(api_info))
        .route("/api/v1/challenges/generate", post(generate_challenge))
        .route("/api/v1/credentials/issue", post(issue_credential))
        .route("/api/v1/credentials/verify", post(verify_credential))
        // Add middleware layers
        .layer(cors_layer())
        .layer(logging_layer())
}
