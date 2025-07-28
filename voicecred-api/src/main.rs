//! VoiceCred API Server

use axum::serve;
use pyo3::prelude::*;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use voicecred_api::create_app;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| {
                    format!("{}=debug,tower_http=debug", env!("CARGO_CRATE_NAME")).into()
                })
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Initialize Python interpreter for PyO3
    info!("Initializing Python interpreter for SpeechBrain integration...");
    pyo3::prepare_freethreaded_python();
    info!("✅ Python interpreter initialized successfully");

    // Create the application
    let app = create_app();

    // Set up the server address
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    let listener = TcpListener::bind(&addr).await?;
    
    info!("VoiceCred API server starting on {}", addr);
    info!("Health check available at: http://{}/health", addr);
    info!("API documentation: http://{}/api/v1", addr);

    // Start the server
    serve(listener, app).await?;

    Ok(())
}