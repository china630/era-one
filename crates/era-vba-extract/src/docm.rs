//! Phase G — extract VBA from lab `.docm` (word/vbaProject.bin).

use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;

use anyhow::{Context, Result};
use base64::Engine;
use zip::ZipArchive;

use crate::bundle::{ProjectBundle, SourceMeta, WorkbookHints};
use crate::xlsm::{document_modules_for, extract_modules_from_cfb, sha256_hex};

const VBA_BIN: &str = "word/vbaProject.bin";

pub fn extract_docm_path(path: &Path) -> Result<ProjectBundle> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    extract_docm_bytes(&bytes, &path.display().to_string())
}

pub fn extract_docm_bytes(bytes: &[u8], path_label: &str) -> Result<ProjectBundle> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).context("docm zip")?;
    let mut vba_bin: Option<Vec<u8>> = None;
    if let Ok(mut f) = zip.by_name(VBA_BIN) {
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        vba_bin = Some(buf);
    }

    let mut workbook = WorkbookHints {
        sheets: vec![],
        udf_formula_hits: vec![],
        has_vba_project: vba_bin.is_some(),
        cfb_entries: vec![],
        vba_format: if vba_bin.is_some() {
            "unknown".into()
        } else {
            "none".into()
        },
    };

    let mut modules = Vec::new();
    let mut document_modules = Vec::new();
    let mut shadow = None;

    if let Some(bin) = vba_bin {
        shadow = Some(base64::engine::general_purpose::STANDARD.encode(&bin));
        let (mods, entries, fmt) = extract_modules_from_cfb(&bin)?;
        workbook.cfb_entries = entries;
        workbook.vba_format = fmt;
        for m in mods {
            document_modules.extend(document_modules_for(&m.name, &m.kind));
            modules.push(m);
        }
    }

    let mut bundle = ProjectBundle {
        source: SourceMeta {
            path: path_label.into(),
            sha256: sha256_hex(bytes),
            kind: "docm".into(),
        },
        modules,
        document_modules,
        forms: vec![],
        references: vec![],
        workbook,
        shadow_vba_blob_b64: shadow,
        class_counts: None,
    };
    bundle = bundle.with_class_counts();
    Ok(bundle)
}
