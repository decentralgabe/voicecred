//! Voice credential creation and validation using JWT format

use crate::{
    challenge::Challenge,
    crypto::KeyPair,
    error::{Result, VoiceCredError},
    voice::VoiceTemplate,
};
use base64::engine::{general_purpose::STANDARD, Engine};
use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Voice credential as a JWT string
pub type Credential = String;

/// JWT claims for voice credentials
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceCredentialClaims {
    /// JWT issuer
    pub iss: String,
    /// JWT subject (user identifier)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub: Option<String>,
    /// JWT audience
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aud: Option<String>,
    /// JWT expiration time (Unix timestamp)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exp: Option<i64>,
    /// JWT not before (Unix timestamp)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nbf: Option<i64>,
    /// JWT issued at (Unix timestamp)
    pub iat: i64,
    /// JWT ID
    pub jti: String,

    // Voice credential specific claims
    /// Voice template (base64 encoded)
    pub voice_template: String,
    /// Challenge ID used during issuance
    pub challenge_id: String,
    /// Confidence score of voice extraction
    pub confidence: f32,
    /// Template version for compatibility
    pub template_version: String,
    /// Credential type
    pub credential_type: String,
}

impl VoiceCredentialClaims {
    /// Create new voice credential claims
    pub fn new(
        issuer: String,
        subject_id: Option<String>,
        voice_template: VoiceTemplate,
        challenge_id: Uuid,
        confidence: f32,
        expires_in: Option<chrono::Duration>,
    ) -> Result<Self> {
        // Encode voice template to base64
        let template_bytes = serde_json::to_vec(&voice_template)?;
        let encoded_template = STANDARD.encode(&template_bytes);

        let now = Utc::now();
        let iat = now.timestamp();
        let exp = expires_in.map(|d| (now + d).timestamp());

        Ok(Self {
            iss: issuer,
            sub: subject_id,
            aud: None,
            exp,
            nbf: Some(iat),
            iat,
            jti: Uuid::new_v4().to_string(),
            voice_template: encoded_template,
            challenge_id: challenge_id.to_string(),
            confidence,
            template_version: voice_template.version,
            credential_type: "VoiceCredential".to_string(),
        })
    }

    /// Extract voice template from claims
    pub fn extract_voice_template(&self) -> Result<VoiceTemplate> {
        let template_bytes = STANDARD.decode(&self.voice_template).map_err(|e| {
            VoiceCredError::credential_validation(format!("Invalid template encoding: {}", e))
        })?;

        let template: VoiceTemplate = serde_json::from_slice(&template_bytes)?;
        template.validate()?;

        Ok(template)
    }

    /// Check if the credential has expired
    pub fn is_expired(&self) -> bool {
        if let Some(exp) = self.exp {
            Utc::now().timestamp() >= exp
        } else {
            false
        }
    }
}

/// Credential issuer for creating JWT voice credentials
#[derive(Debug)]
pub struct CredentialIssuer {
    /// Issuer identifier
    issuer_id: String,
    /// Signing key pair
    key_pair: KeyPair,
    /// Default credential expiration
    default_expiry: Option<chrono::Duration>,
}

impl CredentialIssuer {
    /// Create a new credential issuer
    pub fn new(issuer_id: String, key_pair: KeyPair) -> Self {
        Self {
            issuer_id,
            key_pair,
            default_expiry: Some(chrono::Duration::days(365)), // 1 year default
        }
    }

    /// Create issuer with custom expiration
    pub fn with_expiry(
        issuer_id: String,
        key_pair: KeyPair,
        expiry: Option<chrono::Duration>,
    ) -> Self {
        Self {
            issuer_id,
            key_pair,
            default_expiry: expiry,
        }
    }

    /// Issue a new voice credential as JWT
    pub fn issue_credential(
        &self,
        voice_template: VoiceTemplate,
        challenge: &Challenge,
        subject_id: Option<String>,
        confidence: f32,
    ) -> Result<Credential> {
        // Validate challenge
        if !challenge.is_valid() {
            return Err(VoiceCredError::invalid_challenge(
                "Challenge is expired or already used",
            ));
        }

        // Validate voice template
        voice_template.validate()?;

        // Create JWT claims
        let claims = VoiceCredentialClaims::new(
            self.issuer_id.clone(),
            subject_id,
            voice_template,
            challenge.id,
            confidence,
            self.default_expiry,
        )?;

        // Create JWT header  
        let header = Header::new(Algorithm::HS256); // Use HMAC instead of EdDSA for now

        // Create encoding key from our key pair (using HMAC for simplicity)
        let private_key_bytes = self.key_pair.private_key_bytes();
        let encoding_key = EncodingKey::from_secret(&private_key_bytes);

        // Sign and create JWT
        let token = jsonwebtoken::encode(&header, &claims, &encoding_key)
            .map_err(|e| VoiceCredError::cryptographic(format!("Failed to sign JWT: {}", e)))?;

        Ok(token)
    }

    /// Get the issuer identifier
    pub fn issuer_id(&self) -> &str {
        &self.issuer_id
    }

    /// Get the public key for verification
    pub fn public_key(&self) -> &ed25519_dalek::VerifyingKey {
        self.key_pair.public_key()
    }
}

/// Credential verifier for validating JWT voice credentials
#[derive(Debug)]
pub struct CredentialVerifier {
    /// Trusted issuer public keys
    trusted_issuers: std::collections::HashMap<String, ed25519_dalek::VerifyingKey>,
}

impl CredentialVerifier {
    /// Create a new credential verifier
    pub fn new() -> Self {
        Self {
            trusted_issuers: std::collections::HashMap::new(),
        }
    }

    /// Add a trusted issuer
    pub fn add_trusted_issuer(
        &mut self,
        issuer_id: String,
        public_key: ed25519_dalek::VerifyingKey,
    ) {
        self.trusted_issuers.insert(issuer_id, public_key);
    }

    /// Verify a JWT credential's signature and validity
    pub fn verify_credential(&self, credential: &Credential) -> Result<JwtVerificationResult> {
        // First, try to decode without verification to get the issuer
        let header = jsonwebtoken::decode_header(credential).map_err(|e| {
            VoiceCredError::credential_validation(format!("Invalid JWT header: {}", e))
        })?;

        if header.alg != Algorithm::HS256 {
            return Err(VoiceCredError::credential_validation(
                "Unsupported JWT algorithm, expected HS256".to_string(),
            ));
        }

        // Decode without verification to get claims for issuer lookup
        let token_data_unverified: TokenData<VoiceCredentialClaims> = jsonwebtoken::decode(
            credential,
            &DecodingKey::from_secret(&[]), // Dummy key for unverified decode
            &{
                let mut validation = Validation::new(Algorithm::EdDSA);
                validation.insecure_disable_signature_validation();
                validation
            },
        )
        .map_err(|e| VoiceCredError::credential_validation(format!("Invalid JWT format: {}", e)))?;

        let claims = token_data_unverified.claims;

        // Check if issuer is trusted
        let public_key = self
            .trusted_issuers
            .get(&claims.iss)
            .ok_or_else(|| VoiceCredError::credential_validation("Untrusted issuer".to_string()))?;

        // Create decoding key from public key
        let public_key_bytes = public_key.to_bytes();
        let decoding_key = DecodingKey::from_secret(&public_key_bytes);

        // Verify the JWT signature
        let mut validation = Validation::new(Algorithm::HS256); // Use HMAC instead of EdDSA for now
        validation.set_issuer(&[&claims.iss]);

        let token_data: TokenData<VoiceCredentialClaims> =
            jsonwebtoken::decode(credential, &decoding_key, &validation).map_err(|e| {
                VoiceCredError::credential_validation(format!("JWT verification failed: {}", e))
            })?;

        let verified_claims = token_data.claims;

        // Check expiration
        let not_expired = !verified_claims.is_expired();
        if !not_expired {
            return Err(VoiceCredError::credential_validation(
                "Credential has expired".to_string(),
            ));
        }

        // Extract voice template
        let voice_template = verified_claims.extract_voice_template()?;

        Ok(JwtVerificationResult {
            valid: true,
            claims: verified_claims,
            voice_template,
        })
    }
}

impl Default for CredentialVerifier {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of JWT credential verification
#[derive(Debug, Clone)]
pub struct JwtVerificationResult {
    /// Overall validity (always true if method succeeds)
    pub valid: bool,
    /// Verified JWT claims
    pub claims: VoiceCredentialClaims,
    /// Extracted voice template
    pub voice_template: VoiceTemplate,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::challenge::ChallengeGenerator;
    use crate::crypto::KeyPair;

    #[test]
    fn test_jwt_credential_creation() {
        let key_pair = KeyPair::generate();
        let issuer = CredentialIssuer::new("test-issuer".to_string(), key_pair);

        let voice_template = VoiceTemplate::new(
            vec![0.1; 192],
            crate::voice::NormType::L2,
            "test-v1.0".to_string(),
        );

        let challenge_gen = ChallengeGenerator::new();
        let challenge = challenge_gen.generate().unwrap();

        let credential = issuer
            .issue_credential(
                voice_template,
                &challenge,
                Some("test-user".to_string()),
                0.95,
            )
            .unwrap();

        // Should be a valid JWT string
        assert!(!credential.is_empty());
        assert!(credential.contains("."));

        // Should have 3 parts (header.payload.signature)
        let parts: Vec<&str> = credential.split('.').collect();
        assert_eq!(parts.len(), 3);
    }

    #[test]
    fn test_jwt_credential_verification() {
        let key_pair = KeyPair::generate();
        let issuer = CredentialIssuer::new("test-issuer".to_string(), key_pair);

        let voice_template = VoiceTemplate::new(
            vec![0.1; 192],
            crate::voice::NormType::L2,
            "test-v1.0".to_string(),
        );

        let challenge_gen = ChallengeGenerator::new();
        let challenge = challenge_gen.generate().unwrap();

        let credential = issuer
            .issue_credential(
                voice_template.clone(),
                &challenge,
                Some("test-user".to_string()),
                0.95,
            )
            .unwrap();

        // Create verifier and add trusted issuer
        let mut verifier = CredentialVerifier::new();
        verifier.add_trusted_issuer("test-issuer".to_string(), *issuer.public_key());

        // Verify the credential
        let result = verifier.verify_credential(&credential).unwrap();
        assert!(result.valid);
        assert_eq!(result.claims.iss, "test-issuer");
        assert_eq!(result.claims.sub, Some("test-user".to_string()));
        assert_eq!(result.voice_template.embedding, vec![0.1; 192]);
    }
}
