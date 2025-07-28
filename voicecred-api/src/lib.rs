//! VoiceCred API Library
//!
//! This crate provides HTTP API endpoints for voice credential issuance and verification.

pub mod handlers;
pub mod middleware;
pub mod models;
pub mod server;
pub mod error;

// Re-export commonly used types
pub use error::{ApiError, Result};
pub use server::create_app;

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::{
        ApiError, Result,
        handlers::*,
        models::*,
        server::create_app,
    };
}