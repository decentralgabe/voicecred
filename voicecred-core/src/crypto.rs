//! Cryptographic operations for voice credentials

use crate::error::{Result, VoiceCredError};
use ed25519_dalek::{SigningKey, VerifyingKey, Signer, Verifier};
use rand::{rngs::OsRng, RngCore};
use base64::engine::{Engine, general_purpose::URL_SAFE_NO_PAD};

/// Ed25519 signature wrapper
#[derive(Debug, Clone)]
pub struct Signature(ed25519_dalek::Signature);

impl Signature {
    /// Convert signature to bytes
    pub fn to_bytes(&self) -> [u8; 64] {
        self.0.to_bytes()
    }

    /// Create signature from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let signature = ed25519_dalek::Signature::from_bytes(bytes.try_into()
            .map_err(|_| VoiceCredError::cryptographic("Invalid signature length".to_string()))?);
        Ok(Self(signature))
    }
}

/// Ed25519 key pair for signing operations
#[derive(Debug)]
pub struct KeyPair {
    signing_key: SigningKey,
    verifying_key: VerifyingKey,
}

impl KeyPair {
    /// Generate a new random key pair
    pub fn generate() -> Self {
        let mut secret_bytes = [0u8; 32];
        OsRng.fill_bytes(&mut secret_bytes);
        let signing_key = SigningKey::from_bytes(&secret_bytes);
        let verifying_key = signing_key.verifying_key();
        
        Self {
            signing_key,
            verifying_key,
        }
    }

    /// Create key pair from signing key bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let signing_key = SigningKey::from_bytes(bytes.try_into()
            .map_err(|_| VoiceCredError::cryptographic("Invalid key length".to_string()))?);
        let verifying_key = signing_key.verifying_key();
        
        Ok(Self {
            signing_key,
            verifying_key,
        })
    }

    /// Get the public key
    pub fn public_key(&self) -> &VerifyingKey {
        &self.verifying_key
    }

    /// Get the private key bytes
    pub fn private_key_bytes(&self) -> [u8; 32] {
        self.signing_key.to_bytes()
    }

    /// Get the public key bytes
    pub fn public_key_bytes(&self) -> [u8; 32] {
        self.verifying_key.to_bytes()
    }

    /// Sign data with the private key
    pub fn sign(&self, data: &[u8]) -> Result<Signature> {
        let signature = self.signing_key.sign(data);
        Ok(Signature(signature))
    }

    /// Verify a signature with the public key
    pub fn verify(&self, data: &[u8], signature: &Signature) -> Result<bool> {
        Ok(self.verifying_key.verify(data, &signature.0).is_ok())
    }
}

/// DID (Decentralized Identifier) utilities
pub struct DidUtils;

impl DidUtils {
    /// Create a did:key identifier from a public key
    pub fn create_did_key(public_key: &VerifyingKey) -> String {
        let key_bytes = public_key.to_bytes();
        let encoded_key = URL_SAFE_NO_PAD.encode(&key_bytes);
        format!("did:key:z{}", encoded_key)
    }

    /// Extract public key from did:key identifier
    pub fn extract_public_key(did: &str) -> Result<VerifyingKey> {
        if !did.starts_with("did:key:z") {
            return Err(VoiceCredError::cryptographic(
                "Invalid DID format".to_string()
            ));
        }

        let encoded_key = &did[9..]; // Skip "did:key:z"
        let key_bytes = URL_SAFE_NO_PAD.decode(encoded_key)
            .map_err(|_| VoiceCredError::cryptographic("Invalid key encoding".to_string()))?;

        VerifyingKey::from_bytes(&key_bytes.try_into()
            .map_err(|_| VoiceCredError::cryptographic("Invalid key length".to_string()))?)
            .map_err(|_| VoiceCredError::cryptographic("Invalid public key".to_string()))
    }
}

/// Secure hash utilities
pub struct HashUtils;

impl HashUtils {
    /// SHA-256 hash of data
    pub fn sha256(data: &[u8]) -> [u8; 32] {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(data);
        hasher.finalize().into()
    }

    /// SHA-256 hash as hex string
    pub fn sha256_hex(data: &[u8]) -> String {
        hex::encode(Self::sha256(data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_pair_generation() {
        let key_pair = KeyPair::generate();
        let public_key_bytes = key_pair.public_key_bytes();
        let private_key_bytes = key_pair.private_key_bytes();

        assert_eq!(public_key_bytes.len(), 32);
        assert_eq!(private_key_bytes.len(), 32);
    }

    #[test]
    fn test_signing_and_verification() {
        let key_pair = KeyPair::generate();
        let data = b"test message";
        
        let signature = key_pair.sign(data).unwrap();
        let is_valid = key_pair.verify(data, &signature).unwrap();
        
        assert!(is_valid);
    }

    #[test]
    fn test_signature_serialization() {
        let key_pair = KeyPair::generate();
        let data = b"test message";
        
        let signature = key_pair.sign(data).unwrap();
        let signature_bytes = signature.to_bytes();
        let signature_restored = Signature::from_bytes(&signature_bytes).unwrap();
        
        let is_valid = key_pair.verify(data, &signature_restored).unwrap();
        assert!(is_valid);
    }

    #[test]
    fn test_did_key_creation() {
        let key_pair = KeyPair::generate();
        let did = DidUtils::create_did_key(key_pair.public_key());
        
        assert!(did.starts_with("did:key:z"));
        
        let extracted_key = DidUtils::extract_public_key(&did).unwrap();
        assert_eq!(extracted_key.to_bytes(), key_pair.public_key_bytes());
    }

    #[test]
    fn test_hashing() {
        let data = b"test data";
        let hash = HashUtils::sha256(data);
        let hash_hex = HashUtils::sha256_hex(data);
        
        assert_eq!(hash.len(), 32);
        assert_eq!(hash_hex.len(), 64);
        assert_eq!(hash_hex, hex::encode(hash));
    }

    #[test]
    fn test_key_pair_from_bytes() {
        let original_key_pair = KeyPair::generate();
        let private_bytes = original_key_pair.private_key_bytes();
        
        let restored_key_pair = KeyPair::from_bytes(&private_bytes).unwrap();
        
        assert_eq!(
            original_key_pair.public_key_bytes(),
            restored_key_pair.public_key_bytes()
        );
    }
}