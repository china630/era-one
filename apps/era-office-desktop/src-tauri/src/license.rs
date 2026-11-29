//! Offline device license for Solo (ADR-0010 via `era-license`).
//!
//! Public verifying key is embedded. Signing seed is **test-only** — never in
//! release binaries. Preview: first launch + 365 days, full save, no cell/block caps.

use std::path::{Path, PathBuf};

use era_license::verify;

pub const PREVIEW_DAYS: i64 = 365;

pub const MODULE_SOLO: &str = "office-docs-solo";
pub const MODULE_TABLES_SOLO: &str = "office-tables-solo";
pub const MODULE_PRES_SOLO: &str = "office-pres-solo";
pub const MODULE_PROJECTS_SOLO: &str = "office-projects-solo";

/// Production Ed25519 verifying key (32 bytes). Private key lives in ops
/// `.secrets/solo-license.ed25519.pem` — never commit.
#[allow(dead_code)] // used in non-test builds
pub const SOLO_VERIFYING_KEY: [u8; 32] = [
    207, 121, 162, 223, 247, 251, 237, 50, 226, 187, 158, 15, 214, 3, 239, 220, 140, 142, 107, 13,
    97, 251, 145, 163, 198, 48, 22, 97, 202, 42, 119, 54,
];

/// Lab/test signing seed. Compiled only in tests so a public exe cannot mint ERA1.
#[cfg(test)]
pub const TEST_SIGNING_SEED: [u8; 32] = [7u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseMode {
    Preview,
    Licensed,
    Expired,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LicenseStatus {
    pub mode: LicenseMode,
    pub module: String,
    /// Kept for hub JSON compat; preview/public builds do not cap size.
    pub demo_block_cap: usize,
    pub current_blocks: usize,
    pub can_save: bool,
    pub message: String,
    pub preview_days_left: i64,
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn config_base() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("ERA_OFFICE_CONFIG_DIR") {
        let t = p.trim();
        if !t.is_empty() {
            return Some(PathBuf::from(t));
        }
    }
    dirs::config_dir().map(|b| b.join("era-office"))
}

pub fn verifying_key() -> [u8; 32] {
    #[cfg(test)]
    {
        use ed25519_dalek::SigningKey;
        return SigningKey::from_bytes(&TEST_SIGNING_SEED)
            .verifying_key()
            .to_bytes();
    }
    #[cfg(not(test))]
    {
        SOLO_VERIFYING_KEY
    }
}

fn preview_stamp_path() -> Option<PathBuf> {
    Some(config_base()?.join("preview-started.unix"))
}

/// First-run timestamp (unix). Creates the stamp file if missing.
pub fn preview_started_unix() -> i64 {
    let now = now_unix();
    let Some(path) = preview_stamp_path() else {
        return now;
    };
    if let Ok(raw) = std::fs::read_to_string(&path) {
        if let Ok(ts) = raw.trim().parse::<i64>() {
            if ts > 0 {
                return ts;
            }
        }
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&path, now.to_string());
    now
}

pub fn preview_days_left() -> i64 {
    let start = preview_started_unix();
    let end = start + PREVIEW_DAYS * 86_400;
    let left = (end - now_unix() + 86_399) / 86_400;
    left.max(0)
}

pub fn preview_active() -> bool {
    preview_days_left() > 0
}

fn status_for(token: Option<&str>, module: &str, current: usize) -> LicenseStatus {
    let days = preview_days_left();
    let preview_ok = days > 0;

    if let Some(tok) = token.filter(|t| !t.is_empty()) {
        match verify(tok, &verifying_key()) {
            Ok(claims) if claims.valid_at(now_unix()) && claims.has_module(module) => {
                return LicenseStatus {
                    mode: LicenseMode::Licensed,
                    module: module.into(),
                    demo_block_cap: 0,
                    current_blocks: current,
                    can_save: true,
                    message: format!("Licensed ({})", claims.lid),
                    preview_days_left: days,
                };
            }
            Ok(claims) if !claims.has_module(module) && preview_ok => {
                return preview_status(module, current, days);
            }
            Ok(_) | Err(_) if preview_ok => {
                return preview_status(module, current, days);
            }
            _ => {}
        }
    } else if preview_ok {
        return preview_status(module, current, days);
    }

    LicenseStatus {
        mode: LicenseMode::Expired,
        module: module.into(),
        demo_block_cap: 0,
        current_blocks: current,
        can_save: false,
        message: "Preview year ended — activate an ERA1 license to save".into(),
        preview_days_left: 0,
    }
}

fn preview_status(module: &str, current: usize, days: i64) -> LicenseStatus {
    LicenseStatus {
        mode: LicenseMode::Preview,
        module: module.into(),
        demo_block_cap: 0,
        current_blocks: current,
        can_save: true,
        message: format!("Preview — {days} days left (full save, no size cap)"),
        preview_days_left: days,
    }
}

pub fn status(token: Option<&str>, current_blocks: usize) -> LicenseStatus {
    status_for(token, MODULE_SOLO, current_blocks)
}

pub fn status_tables(token: Option<&str>, current_cells: usize) -> LicenseStatus {
    status_for(token, MODULE_TABLES_SOLO, current_cells)
}

pub fn status_pres(token: Option<&str>, slide_count: usize) -> LicenseStatus {
    status_for(token, MODULE_PRES_SOLO, slide_count)
}

pub fn status_projects(token: Option<&str>, task_count: usize) -> LicenseStatus {
    status_for(token, MODULE_PROJECTS_SOLO, task_count)
}

pub fn resolve_stored_token() -> Option<String> {
    if let Ok(t) = std::env::var("ERA_SOLO_LICENSE") {
        if !t.is_empty() {
            return Some(t);
        }
    }
    load_token_file()
}

fn token_file_path() -> Option<PathBuf> {
    Some(config_base()?.join("solo-license.token"))
}

pub fn load_token_file() -> Option<String> {
    let path = token_file_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    let t = raw.trim().to_string();
    if t.is_empty() {
        None
    } else {
        Some(t)
    }
}

pub fn save_token_file(token: Option<&str>) -> Result<(), String> {
    let path = token_file_path().ok_or_else(|| "no config dir".to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    match token {
        Some(t) if !t.is_empty() => {
            std::fs::write(&path, t.trim()).map_err(|e| e.to_string())?;
        }
        _ => {
            let _ = std::fs::remove_file(&path);
        }
    }
    Ok(())
}

/// Mint a token signed with the **test** seed. Not available in release builds.
#[cfg(test)]
pub fn mint_test_token(modules: &[&str]) -> String {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::Engine;
    use ed25519_dalek::{Signer, SigningKey};
    use serde_json::json;

    let sk = SigningKey::from_bytes(&TEST_SIGNING_SEED);
    let now = now_unix();
    let claims = json!({
        "v": 1,
        "lid": "solo-lab-1",
        "cust": "lab",
        "tenant": "solo",
        "edition": "office-solo",
        "modules": modules,
        "max_nodes": 1,
        "deployment": "solo",
        "iat": now,
        "nbf": now - 60,
        "exp": now + 86_400 * 365,
        "grace_days": 7
    });
    let payload = serde_json::to_vec(&claims).expect("claims json");
    let sig = sk.sign(&payload);
    format!(
        "ERA1.{}.{}",
        URL_SAFE_NO_PAD.encode(&payload),
        URL_SAFE_NO_PAD.encode(sig.to_bytes())
    )
}

#[cfg(test)]
pub fn with_test_config<T>(f: impl FnOnce(&Path) -> T) -> T {
    use std::sync::Mutex;
    static LOCK: Mutex<()> = Mutex::new(());
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    std::env::set_var("ERA_OFFICE_CONFIG_DIR", dir.path());
    let out = f(dir.path());
    std::env::remove_var("ERA_OFFICE_CONFIG_DIR");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_token_is_preview_full_save() {
        with_test_config(|_| {
            let st = status(None, 10_000);
            assert_eq!(st.mode, LicenseMode::Preview);
            assert!(st.can_save);
            assert_eq!(st.demo_block_cap, 0);
            assert!(st.preview_days_left > 0);
        });
    }

    #[test]
    fn expired_preview_cannot_save() {
        with_test_config(|dir| {
            let stamp = dir.join("preview-started.unix");
            let old = now_unix() - (PREVIEW_DAYS + 2) * 86_400;
            std::fs::write(stamp, old.to_string()).unwrap();
            let st = status(None, 1);
            assert_eq!(st.mode, LicenseMode::Expired);
            assert!(!st.can_save);
        });
    }

    #[test]
    fn valid_token_licenses() {
        with_test_config(|_| {
            let tok = mint_test_token(&[MODULE_SOLO]);
            let st = status(Some(&tok), 10_000);
            assert_eq!(st.mode, LicenseMode::Licensed);
            assert!(st.can_save);
        });
    }

    #[test]
    fn wrong_module_stays_preview() {
        with_test_config(|_| {
            let tok = mint_test_token(&["office-tables"]);
            let st = status(Some(&tok), 1);
            assert_eq!(st.mode, LicenseMode::Preview);
            assert!(st.can_save);
        });
    }

    #[test]
    fn tables_module_licenses() {
        with_test_config(|_| {
            let tok = mint_test_token(&[MODULE_TABLES_SOLO]);
            let st = status_tables(Some(&tok), 50_000);
            assert_eq!(st.mode, LicenseMode::Licensed);
            assert!(st.can_save);
            let docs = status(Some(&tok), 1);
            assert_eq!(docs.mode, LicenseMode::Preview);
        });
    }
}
