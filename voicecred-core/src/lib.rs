//! VoiceCred Core Library
//!
//! This crate provides the core functionality for voice-based verifiable credentials,
//! including credential creation, verification, cryptographic operations, and
//! voice template management.

pub mod challenge;
pub mod credential;
pub mod crypto;
pub mod error;
pub mod voice;

// Re-export commonly used types
pub use challenge::{Challenge, ChallengeGenerator};
pub use credential::{
    Credential, CredentialIssuer, CredentialVerifier, JwtVerificationResult, VoiceCredentialClaims,
};
pub use error::{Result, VoiceCredError};
pub use voice::{VoiceComparator, VoiceTemplate};

/// Prelude module for convenient imports
pub mod prelude {
    pub use crate::{
        Challenge, ChallengeGenerator, Credential, CredentialIssuer, CredentialVerifier,
        JwtVerificationResult, Result, VoiceComparator, VoiceCredError, VoiceCredentialClaims,
        VoiceTemplate,
    };
}
