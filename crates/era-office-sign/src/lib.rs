//! ERA Office Sign path (ADR-0030).
//!
//! LocalDev Ed25519 for lab; partner/HSM stubs are interfaces only.
//! Never claim CryptoPro / eIDAS twin.

use base64::Engine;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SignError {
    #[error("verify failed")]
    VerifyFailed,
    #[error("bad key: {0}")]
    BadKey(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("serde: {0}")]
    Serde(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignatureBundle {
    pub provider: String,
    pub alg: String,
    /// Base64 public key (32 bytes for Ed25519).
    pub public_key_b64: String,
    /// Base64 signature over SHA-256(content).
    pub signature_b64: String,
    /// Hex SHA-256 of signed content.
    pub content_sha256_hex: String,
}

pub trait SignProvider {
    fn name(&self) -> &'static str;
    fn sign(&self, content: &[u8]) -> Result<SignatureBundle, SignError>;
    fn verify(&self, content: &[u8], bundle: &SignatureBundle) -> Result<(), SignError>;
}

/// Lab-only Ed25519 keys (file or ephemeral). Air-gap OK; not a national CA.
pub struct LocalDevEd25519 {
    signing: SigningKey,
}

impl LocalDevEd25519 {
    pub fn generate() -> Self {
        Self {
            signing: SigningKey::generate(&mut OsRng),
        }
    }

    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self {
            signing: SigningKey::from_bytes(&seed),
        }
    }

    pub fn verifying_key_bytes(&self) -> [u8; 32] {
        self.signing.verifying_key().to_bytes()
    }
}

impl SignProvider for LocalDevEd25519 {
    fn name(&self) -> &'static str {
        "local_dev_ed25519"
    }

    fn sign(&self, content: &[u8]) -> Result<SignatureBundle, SignError> {
        let digest = Sha256::digest(content);
        let sig = self.signing.sign(&digest);
        Ok(SignatureBundle {
            provider: self.name().into(),
            alg: "ed25519-sha256".into(),
            public_key_b64: base64::engine::general_purpose::STANDARD
                .encode(self.signing.verifying_key().as_bytes()),
            signature_b64: base64::engine::general_purpose::STANDARD.encode(sig.to_bytes()),
            content_sha256_hex: hex_encode(&digest),
        })
    }

    fn verify(&self, content: &[u8], bundle: &SignatureBundle) -> Result<(), SignError> {
        verify_bundle(content, bundle)
    }
}

/// Partner stub — fails closed until contour broker wired.
pub struct AsanSimaPartnerStub;

impl SignProvider for AsanSimaPartnerStub {
    fn name(&self) -> &'static str {
        "asan_sima_partner_stub"
    }

    fn sign(&self, _content: &[u8]) -> Result<SignatureBundle, SignError> {
        Err(SignError::BadKey(
            "partner broker not configured (air-gap stub)".into(),
        ))
    }

    fn verify(&self, content: &[u8], bundle: &SignatureBundle) -> Result<(), SignError> {
        if bundle.provider != self.name() {
            return Err(SignError::VerifyFailed);
        }
        verify_bundle(content, bundle)
    }
}

pub fn verify_bundle(content: &[u8], bundle: &SignatureBundle) -> Result<(), SignError> {
    let digest = Sha256::digest(content);
    if hex_encode(&digest) != bundle.content_sha256_hex {
        return Err(SignError::VerifyFailed);
    }
    let pk = base64::engine::general_purpose::STANDARD
        .decode(&bundle.public_key_b64)
        .map_err(|e| SignError::BadKey(e.to_string()))?;
    let pk: [u8; 32] = pk
        .try_into()
        .map_err(|_| SignError::BadKey("public key length".into()))?;
    let vk = VerifyingKey::from_bytes(&pk).map_err(|e| SignError::BadKey(e.to_string()))?;
    let sig_bytes = base64::engine::general_purpose::STANDARD
        .decode(&bundle.signature_b64)
        .map_err(|e| SignError::BadKey(e.to_string()))?;
    let sig = Signature::from_slice(&sig_bytes).map_err(|e| SignError::BadKey(e.to_string()))?;
    vk.verify(&digest, &sig)
        .map_err(|_| SignError::VerifyFailed)
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_dev_sign_verify_roundtrip() {
        let p = LocalDevEd25519::generate();
        let content = b"era office seal payload";
        let bundle = p.sign(content).unwrap();
        assert_eq!(bundle.provider, "local_dev_ed25519");
        p.verify(content, &bundle).unwrap();
        verify_bundle(content, &bundle).unwrap();
        assert!(verify_bundle(b"tampered", &bundle).is_err());
    }

    #[test]
    fn partner_stub_fails_closed_on_sign() {
        let p = AsanSimaPartnerStub;
        assert!(p.sign(b"x").is_err());
    }
}
