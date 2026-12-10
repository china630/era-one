//! PAPER-09 — Solo ↔ Drive hybrid mapping (ADR-0033).
//! v1: local JSON map + fail-closed upload helper (requires token + server_url).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HybridMap {
    #[serde(default)]
    pub version: u32,
    /// local absolute path → drive_object_id
    #[serde(default)]
    pub bindings: HashMap<String, HybridBinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridBinding {
    pub drive_object_id: String,
    #[serde(default)]
    pub folder_id: Option<String>,
    #[serde(default)]
    pub updated_at_unix: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum HybridError {
    #[error("hybrid disabled: no server_url (air-gap Class C local)")]
    NoServer,
    #[error("hybrid disabled: missing access token")]
    NoToken,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("serde: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("http: {0}")]
    Http(String),
}

pub fn map_path(app_data: &Path) -> PathBuf {
    app_data.join("era-office-hybrid.json")
}

pub fn load_map(app_data: &Path) -> Result<HybridMap, HybridError> {
    let p = map_path(app_data);
    if !p.exists() {
        return Ok(HybridMap {
            version: 1,
            bindings: HashMap::new(),
        });
    }
    let raw = fs::read_to_string(&p)?;
    Ok(serde_json::from_str(&raw)?)
}

pub fn save_map(app_data: &Path, map: &HybridMap) -> Result<(), HybridError> {
    fs::create_dir_all(app_data)?;
    let raw = serde_json::to_string_pretty(map)?;
    fs::write(map_path(app_data), raw)?;
    Ok(())
}

pub fn bind_local(
    app_data: &Path,
    local_path: &str,
    drive_object_id: &str,
    folder_id: Option<String>,
) -> Result<(), HybridError> {
    let mut map = load_map(app_data)?;
    map.version = 1;
    map.bindings.insert(
        local_path.to_string(),
        HybridBinding {
            drive_object_id: drive_object_id.to_string(),
            folder_id,
            updated_at_unix: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0),
        },
    );
    save_map(app_data, &map)
}

/// Put local file bytes to Drive API (Platform), then bind map.
/// `http_post` is injectable for tests; production passes `None` to use reqwest.
pub fn save_file_to_drive(
    app_data: &Path,
    server_url: &str,
    access_token: &str,
    local_path: &Path,
    folder_id: Option<&str>,
) -> Result<String, HybridError> {
    save_file_to_drive_with(app_data, server_url, access_token, local_path, folder_id, None)
}

pub fn save_file_to_drive_with(
    app_data: &Path,
    server_url: &str,
    access_token: &str,
    local_path: &Path,
    folder_id: Option<&str>,
    http_post: Option<&dyn Fn(&str, &str, &[u8], &str, Option<&str>) -> Result<String, HybridError>>,
) -> Result<String, HybridError> {
    if server_url.is_empty() {
        return Err(HybridError::NoServer);
    }
    if access_token.is_empty() {
        return Err(HybridError::NoToken);
    }
    let bytes = fs::read(local_path)?;
    let name = local_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("upload.bin")
        .to_string();
    let base = server_url.trim_end_matches('/');
    let url = format!("{base}/api/v1/drive/objects");
    let id = if let Some(post) = http_post {
        post(&url, access_token, &bytes, &name, folder_id)?
    } else {
        let client = reqwest::blocking::Client::new();
        let form = reqwest::blocking::multipart::Form::new()
            .text("name", name.clone())
            .part(
                "file",
                reqwest::blocking::multipart::Part::bytes(bytes).file_name(name),
            );
        let form = if let Some(fid) = folder_id {
            form.text("folder_id", fid.to_string())
        } else {
            form
        };
        let resp = client
            .post(&url)
            .bearer_auth(access_token)
            .multipart(form)
            .send()
            .map_err(|e| HybridError::Http(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(HybridError::Http(format!("status {}", resp.status())));
        }
        let v: serde_json::Value = resp.json().map_err(|e| HybridError::Http(e.to_string()))?;
        v.get("id")
            .or_else(|| v.get("drive_object_id"))
            .and_then(|x| x.as_str())
            .ok_or_else(|| HybridError::Http("missing id".into()))?
            .to_string()
    };
    bind_local(
        app_data,
        &local_path.to_string_lossy(),
        &id,
        folder_id.map(|s| s.to_string()),
    )?;
    Ok(id)
}

/// Download Drive object to local path (caller confirms overwrite).
pub fn open_file_from_drive(
    app_data: &Path,
    server_url: &str,
    access_token: &str,
    object_id: &str,
    dest: &Path,
) -> Result<(), HybridError> {
    open_file_from_drive_with(app_data, server_url, access_token, object_id, dest, None)
}

pub fn open_file_from_drive_with(
    app_data: &Path,
    server_url: &str,
    access_token: &str,
    object_id: &str,
    dest: &Path,
    http_get: Option<&dyn Fn(&str, &str) -> Result<Vec<u8>, HybridError>>,
) -> Result<(), HybridError> {
    if server_url.is_empty() {
        return Err(HybridError::NoServer);
    }
    if access_token.is_empty() {
        return Err(HybridError::NoToken);
    }
    let base = server_url.trim_end_matches('/');
    let url = format!("{base}/api/v1/drive/objects/{object_id}");
    let bytes = if let Some(get) = http_get {
        get(&url, access_token)?
    } else {
        let client = reqwest::blocking::Client::new();
        let resp = client
            .get(&url)
            .bearer_auth(access_token)
            .send()
            .map_err(|e| HybridError::Http(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(HybridError::Http(format!("status {}", resp.status())));
        }
        resp.bytes()
            .map_err(|e| HybridError::Http(e.to_string()))?
            .to_vec()
    };
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(dest, &bytes)?;
    bind_local(
        app_data,
        &dest.to_string_lossy(),
        object_id,
        None,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn map_roundtrip() {
        let dir = tempdir().unwrap();
        bind_local(dir.path(), "C:/tmp/a.erad", "obj-1", None).unwrap();
        let m = load_map(dir.path()).unwrap();
        assert_eq!(m.bindings["C:/tmp/a.erad"].drive_object_id, "obj-1");
    }

    #[test]
    fn save_open_fail_closed_without_token() {
        let dir = tempdir().unwrap();
        let f = dir.path().join("a.erad");
        fs::write(&f, b"{}").unwrap();
        let err = save_file_to_drive(dir.path(), "http://127.0.0.1:9", "", &f, None).unwrap_err();
        assert!(matches!(err, HybridError::NoToken));
        let err = open_file_from_drive(dir.path(), "http://127.0.0.1:9", "", "oid", &f).unwrap_err();
        assert!(matches!(err, HybridError::NoToken));
    }

    #[test]
    fn mock_drive_save_open_e2e() {
        let dir = tempdir().unwrap();
        let local = dir.path().join("doc.erad");
        fs::write(&local, b"{\"id\":\"mock\"}").unwrap();
        let post = |url: &str, token: &str, bytes: &[u8], name: &str, _fid: Option<&str>| {
            assert!(url.ends_with("/api/v1/drive/objects"));
            assert_eq!(token, "tok");
            assert_eq!(name, "doc.erad");
            assert!(!bytes.is_empty());
            Ok("drive-obj-99".to_string())
        };
        let id = save_file_to_drive_with(
            dir.path(),
            "http://mock.local",
            "tok",
            &local,
            None,
            Some(&post),
        )
        .unwrap();
        assert_eq!(id, "drive-obj-99");
        assert_eq!(
            load_map(dir.path()).unwrap().bindings[&local.to_string_lossy().to_string()]
                .drive_object_id,
            "drive-obj-99"
        );

        let dest = dir.path().join("downloaded.erad");
        let get = |url: &str, token: &str| {
            assert!(url.contains("drive-obj-99"));
            assert_eq!(token, "tok");
            Ok(b"{\"id\":\"from-drive\"}".to_vec())
        };
        open_file_from_drive_with(
            dir.path(),
            "http://mock.local",
            "tok",
            "drive-obj-99",
            &dest,
            Some(&get),
        )
        .unwrap();
        assert_eq!(fs::read_to_string(&dest).unwrap(), "{\"id\":\"from-drive\"}");
    }
}
