//! Solo lab signing key (ADR-0030) — file under app data, no cloud.

use std::fs;
use std::path::Path;

use era_office_sign::{LocalDevEd25519, SignError, SignProvider, SignatureBundle};

pub fn lab_key_path(app_data: &Path) -> std::path::PathBuf {
    app_data.join("sign-lab.seed")
}

pub fn load_or_create_lab_key(app_data: &Path) -> Result<LocalDevEd25519, SignError> {
    fs::create_dir_all(app_data)?;
    let path = lab_key_path(app_data);
    let seed = if path.exists() {
        let bytes = fs::read(&path)?;
        if bytes.len() != 32 {
            return Err(SignError::BadKey("seed length".into()));
        }
        let mut s = [0u8; 32];
        s.copy_from_slice(&bytes);
        s
    } else {
        let mut s = [0u8; 32];
        s[..8].copy_from_slice(b"solo-lab");
        fs::write(&path, s)?;
        s
    };
    Ok(LocalDevEd25519::from_seed(seed))
}

pub fn sign_bytes(app_data: &Path, content: &[u8]) -> Result<SignatureBundle, SignError> {
    let key = load_or_create_lab_key(app_data)?;
    key.sign(content)
}
