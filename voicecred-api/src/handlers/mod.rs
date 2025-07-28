//! HTTP request handlers

pub mod challenges;
pub mod credentials;
pub mod health;

// Re-export handler functions
pub use challenges::generate_challenge;
pub use credentials::{issue_credential, verify_credential};
pub use health::{api_info, health_check};
