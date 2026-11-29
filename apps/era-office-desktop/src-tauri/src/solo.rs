//! Solo Documents session + path I/O (S3/B1). No Drive / WS.
//! Targets: Browser ❌ · Solo ✅ · Corporate ❌

use std::path::{Path, PathBuf};

use era_docs_core::canonical::to_canonical_json;
use era_docs_core::convert::{export_docx, import_docx, import_odt, looks_like_odt};
use era_docs_core::model::EradDocument;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::license::{self, LicenseStatus};

#[derive(Debug, Error)]
pub enum SoloError {
    #[error("{0}")]
    Msg(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Any(#[from] anyhow::Error),
    #[error("preview expired; activate an ERA1 license to save")]
    PreviewExpired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocSnapshot {
    pub path: Option<String>,
    pub dirty: bool,
    pub doc: EradDocument,
    pub license: LicenseStatus,
}

#[derive(Debug)]
pub struct SoloState {
    pub path: Option<PathBuf>,
    pub doc: EradDocument,
    pub dirty: bool,
    pub license_token: Option<String>,
    /// Display title (Drive name stub for full UI).
    pub title: String,
}

impl Default for SoloState {
    fn default() -> Self {
        Self {
            path: None,
            doc: EradDocument::empty(),
            dirty: false,
            license_token: license::resolve_stored_token(),
            title: "Untitled.erad".into(),
        }
    }
}

impl SoloState {
    pub fn license_status(&self) -> LicenseStatus {
        license::status(self.license_token.as_deref(), self.doc.blocks.len())
    }

    pub fn snapshot(&self) -> DocSnapshot {
        DocSnapshot {
            path: self.path.as_ref().map(|p| p.display().to_string()),
            dirty: self.dirty,
            doc: self.doc.clone(),
            license: self.license_status(),
        }
    }

    pub fn new_doc(&mut self) {
        self.path = None;
        self.doc = EradDocument::empty();
        self.dirty = false;
        self.title = "Untitled.erad".into();
    }

    pub fn set_doc_json(&mut self, json: &str) -> Result<(), SoloError> {
        self.doc = serde_json::from_str(json)?;
        self.dirty = true;
        Ok(())
    }

    pub fn open_path(&mut self, path: &Path) -> Result<(), SoloError> {
        let bytes = std::fs::read(path)?;
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        self.doc = match ext.as_str() {
            "docx" => import_docx(&bytes)?,
            "odt" => import_odt(&bytes)?,
            "erad" | "json" | "" => serde_json::from_slice(&bytes)?,
            other => {
                return Err(SoloError::Msg(format!(
                    "unsupported extension .{other}; use .erad, .docx, or .odt"
                )));
            }
        };
        self.path = if ext == "docx" || ext == "odt" {
            None // import → Save As .erad
        } else {
            Some(path.to_path_buf())
        };
        self.dirty = ext == "docx" || ext == "odt";
        if let Some(name) = path.file_name() {
            self.title = name.to_string_lossy().into_owned();
        }
        Ok(())
    }

    pub fn import_docx_bytes(&mut self, bytes: &[u8]) -> Result<(), SoloError> {
        self.doc = if looks_like_odt(bytes) {
            import_odt(bytes)?
        } else {
            import_docx(bytes)?
        };
        self.path = None;
        self.dirty = true;
        Ok(())
    }

    fn assert_can_save(&self) -> Result<(), SoloError> {
        let st = self.license_status();
        if st.can_save {
            return Ok(());
        }
        Err(SoloError::PreviewExpired)
    }

    pub fn save_to(&mut self, path: &Path) -> Result<(), SoloError> {
        self.assert_can_save()?;
        let json = to_canonical_json(&self.doc)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, json.as_bytes())?;
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        if let Some(name) = path.file_name() {
            self.title = name.to_string_lossy().into_owned();
        }
        Ok(())
    }

    pub fn save(&mut self) -> Result<(), SoloError> {
        let path = self
            .path
            .clone()
            .ok_or_else(|| SoloError::Msg("no path — use Save As".into()))?;
        self.save_to(&path)
    }

    pub fn export_docx_to(&self, path: &Path) -> Result<(), SoloError> {
        let bytes = export_docx(&self.doc)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, bytes)?;
        Ok(())
    }

    pub fn set_license_token(&mut self, token: Option<String>) {
        self.license_token = token.filter(|s| !s.is_empty());
        let _ = license::save_token_file(self.license_token.as_deref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::license::{self, mint_test_token, MODULE_SOLO};
    use era_docs_core::model::Block;

    fn fat_doc(n: usize) -> EradDocument {
        let mut doc = EradDocument::empty();
        doc.blocks.clear();
        for i in 0..n {
            doc.blocks.push(Block::paragraph(format!("b{i}"), format!("p{i}")));
        }
        doc
    }

    #[test]
    fn erad_roundtrip_path() {
        crate::license::with_test_config(|dir| {
            let path = dir.join("memo.erad");
            let mut s = SoloState::default();
            s.doc = fat_doc(2);
            s.save_to(&path).unwrap();
            let mut s2 = SoloState::default();
            s2.open_path(&path).unwrap();
            assert_eq!(s2.doc.blocks.len(), 2);
            assert_eq!(s2.path.as_ref().unwrap(), &path);
        });
    }

    #[test]
    fn preview_allows_large_save_without_token() {
        crate::license::with_test_config(|dir| {
            let path = dir.join("big.erad");
            let mut s = SoloState::default();
            s.set_license_token(None);
            s.doc = fat_doc(80);
            s.save_to(&path).unwrap();
        });
    }

    #[test]
    fn expired_preview_blocks_save() {
        crate::license::with_test_config(|dir| {
            let old = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64
                - (license::PREVIEW_DAYS + 2) * 86_400;
            std::fs::write(dir.join("preview-started.unix"), old.to_string()).unwrap();
            let path = dir.join("big.erad");
            let mut s = SoloState::default();
            s.set_license_token(None);
            s.doc = fat_doc(2);
            let err = s.save_to(&path).unwrap_err();
            assert!(matches!(err, SoloError::PreviewExpired));
        });
    }

    #[test]
    fn licensed_can_save_over_cap() {
        crate::license::with_test_config(|dir| {
            let path = dir.join("big.erad");
            let tok = mint_test_token(&[MODULE_SOLO]);
            let mut s = SoloState::default();
            s.set_license_token(Some(tok));
            s.doc = fat_doc(80);
            s.save_to(&path).unwrap();
            assert!(!s.dirty);
        });
    }

    #[test]
    fn docx_export_import_smoke() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out.docx");
        let mut s = SoloState::default();
        s.doc = fat_doc(1);
        s.export_docx_to(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        s.import_docx_bytes(&bytes).unwrap();
        assert!(!s.doc.blocks.is_empty());
    }
}
